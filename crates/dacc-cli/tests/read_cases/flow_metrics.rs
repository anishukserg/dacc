//! Метрики потока (ADR-2026-066, работа w-flow-metrics): `metrics` считает
//! коммиты на работу, долю служебных коммитов, время цикла, захваты против
//! ёмкости проверки, динамику известного долга и возраст заявок — из журнала и
//! git, без часов машины, в тексте и в `--format json`.
//!
//! Фикстура — история с заданными датами коммитера (пока тест не назначит дату,
//! git берёт часы), поэтому все ожидаемые числа точны.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::path::PathBuf;

/// Дата коммитера и автора — переменные окружения git.
fn dated(date: &str) -> [(&'static str, String); 2] {
    [
        (
            "GIT_COMMITTER_DATE",
            format!("{} +0000", date.replace('T', " ")),
        ),
        (
            "GIT_AUTHOR_DATE",
            format!("{} +0000", date.replace('T', " ")),
        ),
    ]
}

/// Команда инструмента с датой коммитера: коммиты `work next` несут её.
fn tool_at(repo: &TempRepo, date: &str, args: &[&str]) -> common::Run {
    let env = dated(date);
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    repo.tool_env(args, &env)
}

/// Коммит всего дерева с датой и трейлером; хуки не нужны: правила сообщений
/// здесь не предмет.
fn commit_at(repo: &TempRepo, date: &str, subject: &str, trailer: &str) {
    repo.git(&["add", "-A"]);
    let mut command = common::clean("git");
    command.current_dir(&repo.root).args([
        "commit",
        "-q",
        "--no-verify",
        "-m",
        subject,
        "-m",
        trailer,
    ]);
    for (key, value) in dated(date) {
        command.env(key, value);
    }
    let out = command.output().expect("git не запустился");
    assert!(
        out.status.success(),
        "commit: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Запись правила с `debts` записями известного долга, исполнитель — w-001.
fn rule(debts: usize) -> String {
    let mut known = String::new();
    for i in 0..debts {
        known.extend([
            "        dacc_work::Known {\n            path: \"crates/alpha/src/d",
            &i.to_string(),
            ".rs\",\n            measure: 7,\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_001),\n        },\n",
        ]);
    }
    format!(
        "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_direct_plan,\n    measure: dacc_rules::Measure::FileLines {{ limit: 5, test_limit: 10 }},\n    known: &[\n{known}    ],\n);\n"
    )
}

/// Запись заявки: открыта `opened`, срок `due`, исход `outcome`.
fn intake(id: &str, opened: &str, due: &str, outcome: &str) -> String {
    format!(
        "dacc_work::intake!(\"{id}\",\n    title: NonEmptyStr::new(\"Заявка\"),\n    kind: IntakeKind::Request,\n    source: NonEmptyStr::new(\"пилот\"),\n    owner: crate::admission::a_agent,\n    opened: date!({opened}),\n    due: dacc_core::date!({due}),\n    outcome: {outcome},\n);\n"
    )
}

/// События gate и landed работы `work` с профилем a-agent; `commit` — значение
/// поля приземления.
fn landing(work: &str, commit: &str) -> String {
    let tree = "a".repeat(40);
    let at = "at = \"2026-10-02T09:12:30Z\"";
    format!(
        "[[events]]\nevent = \"gate\"\nwork = \"{work}\"\n{at}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\nexecutor = \"a-agent\"\n[[events]]\nevent = \"landed\"\nwork = \"{work}\"\n{at}\ncommit = \"{commit}\"\ntree = \"{tree}\"\nexecutor = \"a-agent\"\n"
    )
}

fn append_journal(repo: &TempRepo, text: &str) {
    let path = repo.path("doc/journal.toml");
    let mut journal = std::fs::read_to_string(&path).unwrap_or_default();
    journal.push_str(text);
    repo.write("doc/journal.toml", &journal);
}

/// Репозиторий с восемью коммитами (даты — в комментариях) и связанной копией,
/// захватившей w-004:
///
/// - c0 01.10 08:00 база: план, правило с одним долгом, заявки; не служебный;
/// - c1 02.10 09:00 `work next` w-001: журнал; служебный;
/// - c2 02.10 09:10 содержание w-001 и второй долг; не служебный;
/// - c3 02.10 09:12:30 приземление w-001: журнал; служебный;
/// - c4 03.10 10:00 `work next` w-002: журнал; служебный;
/// - c5 03.10 10:01 содержание и приземление w-002 одним коммитом, долг
///   погашен; не служебный;
/// - c6 04.10 11:00 только запись плана w-005; служебный;
/// - c7 05.10 12:00 `work next` w-003: журнал; служебный; вершина.
fn flow_repo(name: &str) -> (TempRepo, PathBuf) {
    let repo = TempRepo::new(name);
    seed_tree(&repo);
    land_history(&repo);
    let linked = claim_in_linked_copy(&repo);
    (repo, linked)
}

/// Дерево базы: план, правило, заявки, настройка и хук сообщений.
fn seed_tree(repo: &TempRepo) {
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    for id in ["w-001", "w-002", "w-003", "w-004"] {
        repo.write(
            &format!("doc/work/{id}.rs"),
            "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
        );
    }
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "doc/admission/a-agent.rs",
        "dacc_work::admission!(\"a-agent\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"тест\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/rule/r-file-size.rs", &rule(1));
    repo.write(
        "doc/intake/i-old.rs",
        &intake(
            "i-old",
            "2026, 9, 20",
            "2026, 10, 30",
            "IntakeOutcome::Open",
        ),
    );
    repo.write(
        "doc/intake/i-new.rs",
        &intake(
            "i-new",
            "2026, 10, 3",
            "2026, 10, 30",
            "IntakeOutcome::Open",
        ),
    );
    repo.write(
        "doc/intake/i-shut.rs",
        &intake(
            "i-shut",
            "2026, 9, 1",
            "2026, 10, 30",
            "IntakeOutcome::Rejected { reason: NonEmptyStr::new(\"нет\") }",
        ),
    );
    repo.write(
        "dacc.toml",
        "verification_capacity = \"2\"\ndebt_capacity = \"5\"\n",
    );
    repo.set_executor("a-agent");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
}

/// Коммиты c0–c7 с датами; последний — `work next` w-003.
fn land_history(repo: &TempRepo) {
    commit_at(
        repo,
        "2026-10-01T08:00:00",
        "[CHORE](cli): база",
        "Dacc-Slice: s-001",
    );

    let next = tool_at(repo, "2026-10-02T09:00:00", &["work", "next"]);
    assert_eq!(next.code, 0, "{}", next.output());
    repo.write("crates/alpha/src/lib.rs", "//! Member.\n");
    repo.write("doc/rule/r-file-size.rs", &rule(2));
    commit_at(
        repo,
        "2026-10-02T09:10:00",
        "[FEAT](cli): значение",
        "Dacc-Work: w-001",
    );
    append_journal(repo, &landing("w-001", &"b".repeat(40)));
    repo.git(&["update-ref", "-d", "refs/dacc/claims/w-001"]);
    commit_at(
        repo,
        "2026-10-02T09:12:30",
        "[PLAN](cli): work w-001 landed",
        "Dacc-Work: w-001",
    );

    let next = tool_at(repo, "2026-10-03T10:00:00", &["work", "next"]);
    assert_eq!(next.code, 0, "{}", next.output());
    repo.write("crates/alpha/src/lib.rs", "//! Member.\n//! Second.\n");
    repo.write("doc/rule/r-file-size.rs", &rule(0));
    append_journal(repo, &landing("w-002", "self"));
    repo.git(&["update-ref", "-d", "refs/dacc/claims/w-002"]);
    commit_at(
        repo,
        "2026-10-03T10:01:00",
        "[FEAT](cli): второе",
        "Dacc-Work: w-002",
    );

    repo.write(
        "doc/work/w-005.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Пятая\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    commit_at(
        repo,
        "2026-10-04T11:00:00",
        "[PLAN](work): пятая работа",
        "Dacc-Slice: s-001",
    );

    let next = tool_at(repo, "2026-10-05T12:00:00", &["work", "next"]);
    assert_eq!(next.code, 0, "{}", next.output());
    assert!(
        next.stdout.contains("work w-003 taken"),
        "{}",
        next.output()
    );
}

/// Связанная копия захватывает следующую работу: w-004. Возвращает её путь.
fn claim_in_linked_copy(repo: &TempRepo) -> PathBuf {
    let linked = repo.beside("wt-flow");
    repo.git(&[
        "worktree",
        "add",
        "-q",
        linked.to_str().expect("путь в UTF-8"),
        "-b",
        "wt-flow",
    ]);
    let taken = repo.tool_in(&linked, &["work", "next"]);
    assert_eq!(taken.code, 0, "{}", taken.output());
    assert!(
        taken.stdout.contains("work w-004 taken"),
        "{}",
        taken.output()
    );
    linked
}

/// Корень рабочей копии глазами git — то, что записывает захват.
fn toplevel(dir: &std::path::Path) -> String {
    let out = common::clean("git")
        .current_dir(dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .expect("git не запустился");
    String::from_utf8_lossy(&out.stdout).trim_end().to_owned()
}

/// Объект `flow` из исхода `metrics --format json`.
fn flow_json(repo: &TempRepo) -> String {
    let run = repo.tool(&["metrics", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let outcome = run.verdict().to_owned();
    let (_, flow) = outcome
        .split_once("\"flow\":")
        .unwrap_or_else(|| panic!("в исходе нет данных flow:\n{}", run.output()));
    flow.to_owned()
}

/// Красный до работы: `metrics` не знал коммитов на работу. Работы w-001 (c1,
/// c2, c3) и w-002 (c4, c5) приземлены тремя и двумя коммитами.
#[test]
fn commits_per_landed_work_are_counted_from_trailers() {
    let (repo, _linked) = flow_repo("flow-per-work");
    let run = repo.tool(&["metrics"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains(
            "commits per work: 2.50 over 2 landed works (5 commits, p50 2, max 3 in w-001, 0 in one commit, 0 without commits)\n"
        ),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(
        flow.contains("\"commits_per_work\":{\"landed\":2,\"commits\":5,\"mean\":2.50,\"p50\":2,\"max\":3,\"max_work\":\"w-001\",\"one_commit\":0,\"without_commits\":0,\"by_work\":{\"w-001\":3,\"w-002\":2}}"),
        "{flow}"
    );
}

/// Служебный коммит меняет только журнал или записи плана: c1, c3, c4, c6, c7
/// из восьми. Знаменатель — те же `commits: 8 total`, что печатает metrics.
#[test]
fn the_service_share_counts_journal_and_plan_only_commits() {
    let (repo, _linked) = flow_repo("flow-service");
    let run = repo.tool(&["metrics"]);
    assert!(run.stdout.contains("commits: 8 total"), "{}", run.output());
    assert!(
        run.stdout.contains("service commits: 5 of 8 (62.5%)\n"),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(
        flow.contains("\"service_commits\":{\"service\":5,\"total\":8,\"permille\":625}"),
        "{flow}"
    );
}

/// Время цикла — по датам коммитов, внёсших started и landed: w-001 c1 → c3
/// 750 секунд, w-002 c4 → c5 60 секунд. Поле `at` событий — часы машины
/// теста — на число не влияет.
#[test]
fn cycle_time_follows_commit_dates_not_event_times() {
    let (repo, _linked) = flow_repo("flow-cycle");
    let run = repo.tool(&["metrics"]);
    assert!(
        run.stdout.contains(
            "cycle time: 2 of 2 landed works measured, p50 1m00s, p90 12m30s, max 12m30s (w-001)\n"
        ),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(
        flow.contains("\"cycle_time\":{\"measured\":2,\"unmeasured\":0,\"p50_seconds\":60,\"p90_seconds\":750,\"max_seconds\":750,\"by_work\":{\"w-001\":750,\"w-002\":60}}"),
        "{flow}"
    );
}

/// Захваты в полёте — те же, что считает `work next`: w-003 начата здесь,
/// w-004 захвачена связанной копией; ёмкость 2 занята, и `work next` отказывает
/// кодом wip-limit, называя те же две работы. Время захвата — время события
/// started.
#[test]
fn claims_in_flight_agree_with_the_capacity_work_next_enforces() {
    let (repo, linked) = flow_repo("flow-claims");
    let run = repo.tool(&["metrics"]);
    assert!(
        run.stdout.contains("claims in flight: 2 of 2"),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(
        flow.contains("\"claims\":{\"capacity\":2,\"capacity_set\":true,\"in_flight\":2,\"works\":[{\"work\":\"w-003\",\"state\":\"started\",\"worktree\":null,\"claimed_at\":\""),
        "{flow}"
    );
    let journal = std::fs::read_to_string(repo.path("doc/journal.toml")).expect("журнал");
    let started = journal
        .split("[[events]]\n")
        .find(|event| event.contains("event = \"started\"\nwork = \"w-003\"\n"))
        .expect("started w-003");
    let at = started
        .lines()
        .find_map(|line| line.strip_prefix("at = \""))
        .expect("at")
        .trim_end_matches('"');
    assert!(
        flow.contains(&format!("\"claimed_at\":\"{at}\"")),
        "{at}: {flow}"
    );
    assert!(
        flow.contains(&format!(
            "{{\"work\":\"w-004\",\"state\":\"claimed\",\"worktree\":\"{}\"",
            toplevel(&linked)
        )),
        "{flow}"
    );
    let refused = repo.tool(&["work", "next"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(refused.stdout.contains("wip-limit"), "{}", refused.output());
    assert!(
        refused.stdout.contains("w-003, w-004"),
        "{}",
        refused.output()
    );
}

/// Динамика известного долга — число записей `known` на последних коммитах,
/// менявших каталог правил: 1, 2, 0; сейчас 0 при ёмкости 5.
#[test]
fn the_known_debt_trend_is_counted_at_each_rule_record_commit() {
    let (repo, _linked) = flow_repo("flow-debt");
    let run = repo.tool(&["metrics"]);
    assert!(
        run.stdout.contains("known debt: 0 now, debt_capacity 5; at the last 3 commits that touched doc/rule: 1, 2, 0\n"),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(flow.contains("\"known_debt\":{\"now\":0,\"capacity\":5,\"scope\":\"commits that touched doc/rule\",\"points\":["), "{flow}");
    for (at, known) in [
        ("2026-10-01T08:00:00Z", 1),
        ("2026-10-02T09:10:00Z", 2),
        ("2026-10-03T10:01:00Z", 0),
    ] {
        assert!(
            flow.contains(&format!("\"at\":\"{at}\",\"known\":{known}}}")),
            "{at}: {flow}"
        );
    }
}

/// Возраст заявки — дни от `opened` до дня HEAD (05.10), а не до сегодня:
/// i-old 15 дней, i-new 2; решённая заявка не считается.
#[test]
fn intake_age_is_judged_at_the_head_committer_date() {
    let (repo, _linked) = flow_repo("flow-intake");
    let run = repo.tool(&["metrics"]);
    assert!(
        run.stdout.contains("intakes: 2 open, judged at 2026-10-05: i-old 15 days (opened 2026-09-20), i-new 2 days (opened 2026-10-03)\n"),
        "{}",
        run.output()
    );
    let flow = flow_json(&repo);
    assert!(
        flow.contains("\"intakes\":{\"judged_day\":\"2026-10-05\",\"open\":2,\"oldest_days\":15,\"items\":[{\"id\":\"i-old\",\"opened\":\"2026-09-20\",\"due\":\"2026-10-30\",\"age_days\":15},{\"id\":\"i-new\",\"opened\":\"2026-10-03\",\"due\":\"2026-10-30\",\"age_days\":2}]}"),
        "{flow}"
    );
}

/// Детерминизм: тот же репозиторий даёт тот же вывод и через секунду; часы
/// машины в числа не входят.
#[test]
fn the_same_repository_gives_the_same_output() {
    let (repo, _linked) = flow_repo("flow-determinism");
    let first = repo.tool(&["metrics"]);
    let first_json = repo.tool(&["metrics", "--format", "json"]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let second = repo.tool(&["metrics"]);
    let second_json = repo.tool(&["metrics", "--format", "json"]);
    assert_eq!(first.code, 0, "{}", first.output());
    assert!(
        first.stdout.contains("service commits:"),
        "{}",
        first.output()
    );
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first_json.stdout, second_json.stdout);
}
