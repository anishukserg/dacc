//! Окно метрик `--since` (работа w-metrics-window, заявка i-metrics-window):
//! коммиты на работу, доля служебных коммитов, время цикла и приземления по
//! исполнителям считаются по окну; точечные показатели (захваты, заявки на
//! HEAD) от окна не зависят.
//!
//! Фикстура — линейная история из десяти коммитов с заданными датами
//! коммитера (пока тест не назначит дату, git берёт часы), поэтому все
//! ожидаемые числа точны. Первые семь коммитов — прежний ритуал (начало и
//! приземление отдельными служебными коммитами), три последних — `work done`
//! (содержание и журнал одним коммитом):
//!
//! - c0 01.10 08:00 база: план, заявка; не служебный;
//! - c1 02.10 09:00 started w-001: журнал; служебный;
//! - c2 02.10 09:10 содержание w-001;
//! - c3 02.10 09:12 landed w-001: журнал; служебный;
//! - c4 03.10 10:00 started w-002: журнал; служебный;
//! - c5 03.10 10:05 содержание w-002;
//! - c6 03.10 10:10 landed w-002 и started w-004: журнал; служебный;
//! - c7 10.10 11:00 содержание и started+landed w-003 одним коммитом;
//! - c8 11.10 00:30 +0900 (10.10 15:30 UTC) содержание и landed w-004;
//! - c9 12.10 12:00 запись плана w-005; служебный.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

use crate::common;

use common::json::{parse, Json};
use common::TempRepo;

/// Коммит всего дерева с датой коммитера (вместе с часовым поясом) и
/// трейлером; хуки не нужны: правила сообщений здесь не предмет.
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
    command
        .env("GIT_COMMITTER_DATE", date)
        .env("GIT_AUTHOR_DATE", date);
    let out = command.output().expect("git не запустился");
    assert!(
        out.status.success(),
        "commit: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn append_journal(repo: &TempRepo, text: &str) {
    let path = repo.path("doc/journal.toml");
    let mut journal = std::fs::read_to_string(&path).unwrap_or_default();
    journal.push_str(text);
    repo.write("doc/journal.toml", &journal);
}

fn started(work: &str) -> String {
    format!("[[events]]\nevent = \"started\"\nwork = \"{work}\"\nat = \"2026-10-02T09:00:00Z\"\n")
}

/// События gate и landed работы `work`, приземлённой профилем `executor`.
fn landed(work: &str, executor: &str) -> String {
    let tree = "a".repeat(40);
    let at = "at = \"2026-10-02T09:12:30Z\"";
    format!(
        "[[events]]\nevent = \"gate\"\nwork = \"{work}\"\n{at}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\nexecutor = \"{executor}\"\n[[events]]\nevent = \"landed\"\nwork = \"{work}\"\n{at}\ncommit = \"self\"\ntree = \"{tree}\"\nexecutor = \"{executor}\"\n"
    )
}

fn admission(id: &str) -> String {
    format!(
        "dacc_work::admission!(\"{id}\",\n    identity: Identity::Agent {{ name: NonEmptyStr::new(\"тест\"), model: NonEmptyStr::new(\"модель\") }},\n    rights: Rights {{ authorship: true, landing: true, irreversible: true }},\n);\n"
    )
}

fn work(title: &str) -> String {
    format!("dacc_work::work!(1,\n    title: NonEmptyStr::new(\"{title}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n")
}

/// Репозиторий из десяти коммитов (см. описание файла). Возвращает его и
/// хэши коммитов c0…c9.
fn window_repo(name: &str) -> (TempRepo, Vec<String>) {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    for id in ["w-001", "w-002", "w-003", "w-004"] {
        repo.write(&format!("doc/work/{id}.rs"), &work("Работа"));
    }
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write("doc/admission/a-old.rs", &admission("a-old"));
    repo.write("doc/admission/a-done.rs", &admission("a-done"));
    repo.write(
        "doc/intake/i-old.rs",
        "dacc_work::intake!(\"i-old\",\n    title: NonEmptyStr::new(\"Заявка\"),\n    kind: IntakeKind::Request,\n    source: NonEmptyStr::new(\"пилот\"),\n    owner: crate::admission::a_old,\n    opened: date!(2026, 9, 20),\n    due: dacc_core::date!(2026, 10, 30),\n    outcome: IntakeOutcome::Open,\n);\n",
    );
    repo.write("dacc.toml", "verification_capacity = \"2\"\n");
    let mut shas = Vec::new();
    let mut step = |date: &str, subject: &str, trailer: &str| {
        commit_at(&repo, date, subject, trailer);
        shas.push(repo.git(&["rev-parse", "HEAD"]).trim().to_owned());
    };
    step("2026-10-01 08:00:00 +0000", "c0 base", "Dacc-Slice: s-001");

    append_journal(&repo, &started("w-001"));
    step(
        "2026-10-02 09:00:00 +0000",
        "c1 start 1",
        "Dacc-Work: w-001",
    );
    repo.write("crates/alpha/src/lib.rs", "//! One.\n");
    step("2026-10-02 09:10:00 +0000", "c2 work 1", "Dacc-Work: w-001");
    append_journal(&repo, &landed("w-001", "a-old"));
    step("2026-10-02 09:12:00 +0000", "c3 land 1", "Dacc-Work: w-001");

    append_journal(&repo, &started("w-002"));
    step(
        "2026-10-03 10:00:00 +0000",
        "c4 start 2",
        "Dacc-Work: w-002",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Two.\n");
    step("2026-10-03 10:05:00 +0000", "c5 work 2", "Dacc-Work: w-002");
    append_journal(&repo, &(landed("w-002", "a-old") + &started("w-004")));
    step("2026-10-03 10:10:00 +0000", "c6 land 2", "Dacc-Work: w-002");

    repo.write("crates/alpha/src/lib.rs", "//! Three.\n");
    append_journal(&repo, &(started("w-003") + &landed("w-003", "a-done")));
    step("2026-10-10 11:00:00 +0000", "c7 done 3", "Dacc-Work: w-003");
    repo.write("crates/alpha/src/lib.rs", "//! Four.\n");
    append_journal(&repo, &landed("w-004", "a-done"));
    step("2026-10-11 00:30:00 +0900", "c8 done 4", "Dacc-Work: w-004");
    repo.write("doc/work/w-005.rs", &work("Пятая"));
    step(
        "2026-10-12 12:00:00 +0000",
        "c9 plan 5",
        "Dacc-Slice: s-001",
    );
    (repo, shas)
}

/// Исход `metrics --format json` последней строкой вывода.
fn outcome_of(repo: &TempRepo, extra: &[&str]) -> String {
    let mut args = vec!["metrics", "--format", "json"];
    args.extend_from_slice(extra);
    repo.tool(&args).verdict().to_owned()
}

/// Объект `flow` из исхода: текст до конца исхода.
fn flow_of(repo: &TempRepo, extra: &[&str]) -> String {
    let outcome = outcome_of(repo, extra);
    let (_, flow) = outcome
        .split_once("\"flow\":")
        .unwrap_or_else(|| panic!("в исходе нет данных flow:\n{outcome}"));
    flow.to_owned()
}

/// Разобранный объект `window` из `flow`. Читатель сценариев не знает дробных
/// чисел, которые есть в остальных показателях, поэтому разбирается только
/// окно — объект без вложенных объектов.
fn window_of(repo: &TempRepo, extra: &[&str]) -> Json {
    let flow = flow_of(repo, extra);
    let (_, rest) = flow
        .split_once("\"window\":")
        .unwrap_or_else(|| panic!("в flow нет окна: {flow}"));
    let end = rest.find('}').expect("окно не закрыто");
    parse(&rest[..=end])
}

/// Показатели окна: все строки, кроме строк самого окна, и выход.
fn lines_with(repo: &TempRepo, extra: &[&str]) -> Vec<String> {
    let mut args = vec!["metrics"];
    args.extend_from_slice(extra);
    let run = repo.tool(&args);
    assert_eq!(run.code, 0, "{}", run.output());
    run.stdout.lines().map(str::to_owned).collect()
}

fn line<'a>(lines: &'a [String], prefix: &str) -> &'a str {
    lines
        .iter()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("нет строки {prefix:?}:\n{}", lines.join("\n")))
}

/// Без `--since` окно — вся история; числа те, что были до окна.
#[test]
fn without_since_the_window_is_the_whole_history() {
    let (repo, _) = window_repo("window-whole");
    let lines = lines_with(&repo, &[]);
    assert_eq!(lines[0], "window: whole history, 10 commits");
    assert_eq!(
        line(&lines, "service commits:"),
        "service commits: 5 of 10 (50.0%)"
    );
    assert_eq!(
        line(&lines, "commits per work:"),
        "commits per work: 2.00 over 4 landed works (8 commits, p50 1, max 3 in w-001, 2 in one commit, 0 without commits)"
    );
    assert_eq!(
        line(&lines, "cycle time:"),
        "cycle time: 4 of 4 landed works measured, p50 10m00s, p90 7d05h, max 7d05h (w-004)"
    );
    assert_eq!(
        line(&lines, "landings by executor:"),
        "landings by executor: a-done 2, a-old 2"
    );
}

/// Красный до работы: окна не было. Окно после c6 оставляет c7…c9, и доля
/// служебных коммитов в нём 1 из 3, а не 5 из 10; работы считаются по
/// приземлению в окне, цикл w-004 идёт от начала до окна.
#[test]
fn a_rev_window_restricts_the_history_based_metrics() {
    let (repo, shas) = window_repo("window-rev");
    let lines = lines_with(&repo, &["--since", &shas[6]]);
    assert_eq!(
        lines[0],
        format!("window: since {} (2026-10-03), 3 commits", &shas[6][..7])
    );
    assert!(
        lines[1].starts_with("window applies to: landings by executor, commits per work, service commits, cycle time; not to: "),
        "{}",
        lines[1]
    );
    assert_eq!(
        line(&lines, "service commits:"),
        "service commits: 1 of 3 (33.3%)"
    );
    assert_eq!(
        line(&lines, "commits per work:"),
        "commits per work: 1.00 over 2 landed works (2 commits, p50 1, max 1 in w-003, 2 in one commit, 0 without commits)"
    );
    assert_eq!(
        line(&lines, "cycle time:"),
        "cycle time: 2 of 2 landed works measured, p50 0s, p90 7d05h, max 7d05h (w-004)"
    );
    assert_eq!(
        line(&lines, "landings by executor:"),
        "landings by executor: a-done 2"
    );
    // Счётчики всего реестра окну не подчиняются.
    assert_eq!(line(&lines, "commits:"), "commits: 10 total, 10 with basis");
}

/// Точечные показатели — захваты и возраст заявок на HEAD — от окна не
/// зависят и совпадают с показателями всей истории.
#[test]
fn point_in_time_metrics_ignore_the_window() {
    let (repo, shas) = window_repo("window-point");
    let whole = lines_with(&repo, &[]);
    let windowed = lines_with(&repo, &["--since", &shas[6]]);
    for prefix in ["claims in flight:", "intakes:", "known debt:"] {
        assert_eq!(line(&whole, prefix), line(&windowed, prefix));
    }
    assert!(line(&windowed, "intakes:").contains("judged at 2026-10-12"));
}

/// Дата и ревизия, ставящие границу в одно место, дают одно окно: c6 —
/// последний коммит до 10.10, c7 — первый в этот день.
#[test]
fn the_date_form_and_the_rev_form_agree_for_an_equivalent_boundary() {
    let (repo, shas) = window_repo("window-agree");
    let by_rev = lines_with(&repo, &["--since", &shas[6]]);
    let by_date = lines_with(&repo, &["--since", "2026-10-10"]);
    assert_eq!(by_date[0], "window: since 2026-10-10, 3 commits");
    // Кроме строки окна, ответы совпадают строка в строку.
    assert_eq!(by_rev[1..], by_date[1..]);
    let rev_flow = flow_of(&repo, &["--since", &shas[6]]);
    let date_flow = flow_of(&repo, &["--since", "2026-10-10"]);
    let tail = |flow: &str| {
        flow.split_once("\"commits_per_work\":")
            .map(|t| t.1.to_owned())
    };
    assert!(tail(&rev_flow).is_some());
    assert_eq!(tail(&rev_flow), tail(&date_flow));
}

/// Дата сравнивается с днём даты коммитера в часовом поясе самого коммита
/// (как день суда заявки): c8 записан в 00:30 +0900 11.10, то есть 10.10
/// по UTC, и входит в окно с 11.10.
#[test]
fn a_date_is_matched_by_the_committer_day_in_the_commits_own_timezone() {
    let (repo, _) = window_repo("window-tz");
    let eleventh = lines_with(&repo, &["--since", "2026-10-11"]);
    assert_eq!(eleventh[0], "window: since 2026-10-11, 2 commits");
    assert_eq!(
        line(&eleventh, "service commits:"),
        "service commits: 1 of 2 (50.0%)"
    );
    let twelfth = lines_with(&repo, &["--since", "2026-10-12"]);
    assert_eq!(twelfth[0], "window: since 2026-10-12, 1 commit");
    let after = lines_with(&repo, &["--since", "2026-10-13"]);
    assert_eq!(after[0], "window: since 2026-10-13, 0 commits");
    assert_eq!(line(&after, "service commits:"), "service commits: 0 of 0");
    assert_eq!(
        line(&after, "commits per work:"),
        "commits per work: none (no landed works)"
    );
}

/// Окно в `data.flow.window`: режим, заданное значение, коммит и день границы,
/// число коммитов и показатели, которым окно подчинено.
#[test]
fn the_json_flow_carries_the_window_object() {
    let (repo, shas) = window_repo("window-json");
    let window = window_of(&repo, &[]);
    assert_eq!(
        window.keys(),
        ["mode", "since", "commit", "day", "commits", "applies_to"]
    );
    assert_eq!(window.get("mode").text(), "whole");
    assert_eq!(window.get("since"), &Json::Null);
    assert_eq!(window.get("commits"), &Json::Number("10".to_owned()));

    let window = window_of(&repo, &["--since", &shas[6][..9]]);
    assert_eq!(window.get("mode").text(), "rev");
    assert_eq!(window.get("since").text(), &shas[6][..9]);
    assert_eq!(window.get("commit").text(), shas[6]);
    assert_eq!(window.get("day").text(), "2026-10-03");
    assert_eq!(window.get("commits"), &Json::Number("3".to_owned()));
    assert_eq!(
        window.get("applies_to").list(),
        [
            Json::Text("landings_by_executor".to_owned()),
            Json::Text("commits_per_work".to_owned()),
            Json::Text("service_commits".to_owned()),
            Json::Text("cycle_time".to_owned()),
        ]
    );
    let flow = flow_of(&repo, &["--since", &shas[6][..9]]);
    assert!(
        flow.contains("\"service_commits\":{\"service\":1,\"total\":3,\"permille\":333}"),
        "{flow}"
    );

    let window = window_of(&repo, &["--since", "2026-10-11"]);
    assert_eq!(window.get("mode").text(), "date");
    assert_eq!(window.get("day").text(), "2026-10-11");
    assert_eq!(window.get("commit"), &Json::Null);
}

/// Негодное `--since` отказом с кодом и строкой `fix:`: неизвестная
/// ревизия, негодная дата, коммит вне истории HEAD и флаг без значения.
#[test]
fn a_bad_since_is_refused_with_a_code_and_a_fix() {
    let (repo, shas) = window_repo("window-bad");
    let aside = repo
        .git(&["commit-tree", "HEAD^{tree}", "-p", &shas[1], "-m", "aside"])
        .trim()
        .to_owned();
    for (value, why) in [
        ("no-such-revision", "not a commit"),
        ("2026-13-45", "not a calendar date"),
        ("2026-02-30", "not a calendar date"),
        (aside.as_str(), "not in the history of HEAD"),
    ] {
        let run = repo.tool(&["metrics", "--since", value]);
        assert_ne!(run.code, 0, "{value}: {}", run.output());
        let out = run.output();
        assert!(out.contains("since-invalid"), "{value}: {out}");
        assert!(out.contains(why), "{value}: {out}");
        assert!(
            out.contains("fix: pass --since <revision>"),
            "{value}: {out}"
        );
        let outcome = parse(&outcome_of(&repo, &["--since", value]));
        assert_eq!(outcome.get("ok"), &Json::Bool(false), "{value}");
        assert_eq!(outcome.get("code").text(), "since-invalid", "{value}");
        assert!(outcome.get("fix").text().contains("YYYY-MM-DD"), "{value}");
    }
    let bare = repo.tool(&["metrics", "--since"]);
    assert_ne!(bare.code, 0, "{}", bare.output());
    assert!(
        bare.output().contains("flag-needs-value"),
        "{}",
        bare.output()
    );
}
