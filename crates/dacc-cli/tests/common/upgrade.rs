//! Реестры записей upgrade! и разбор ответа команды `upgrade` для сценариев
//! `upgrade_action` и `upgrade_action_json` (работа w-upgrade-action).
#![expect(clippy::integer_division, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 9 мест на 2026-12-15")]

use super::json::{parse, Json};
use super::{Run, TempRepo};

/// Потолок читающих команд в байтах.
pub const LIMIT: usize = 8192;

/// Запись upgrade! с действием; `None` — запись старой формы, без секции.
pub fn record(slug: &str, to: &str, action: Option<&str>, subject: &str, how: &str) -> String {
    let section = action.map_or_else(String::new, |action| {
        format!("; action: dacc_work::UpgradeAction::{action}")
    });
    format!(
        "dacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"{to}\"),\n    subject: NonEmptyStr::new(\"{subject}\"),\n    how: NonEmptyStr::new(\"{how}\"){section}\n);\n"
    )
}

pub fn repo_with(name: &str, records: &[(&str, &str, Option<&str>, &str, &str)]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    for (slug, to, action, subject, how) in records {
        repo.write(
            &format!("doc/upgrade/{slug}.rs"),
            &record(slug, to, *action, subject, how),
        );
    }
    repo
}

/// Реестр из четырёх записей: две обязательные (одна явно, одна старой формы) и
/// две, где делать нечего.
pub fn mixed(name: &str) -> TempRepo {
    repo_with(
        name,
        &[
            (
                "u-0-7-0-old",
                "0.7.0",
                None,
                "old form subject",
                "HOW-OLD do this",
            ),
            (
                "u-0-7-0-quiet",
                "0.7.0",
                Some("None"),
                "quiet subject",
                "HOW-QUIET never shown",
            ),
            (
                "u-0-8-0-must",
                "0.8.0",
                Some("Required"),
                "must subject",
                "HOW-MUST do that",
            ),
            (
                "u-0-8-0-calm",
                "0.8.0",
                Some("None"),
                "calm subject",
                "HOW-CALM never shown",
            ),
        ],
    )
}

pub fn stdout(repo: &TempRepo, args: &[&str]) -> String {
    let run = repo.tool(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.output());
    run.stdout
}

pub fn at(out: &str, needle: &str) -> usize {
    out.find(needle)
        .unwrap_or_else(|| panic!("{needle} нет в:\n{out}"))
}

/// Исход команды: последняя строка вывода, разобранная и проверенная.
pub fn outcome_of(run: &Run) -> Json {
    assert_eq!(run.code, 0, "{}", run.output());
    let outcome = parse(run.stdout.lines().last().unwrap_or(""));
    assert_eq!(
        outcome.get("schema").text(),
        "dacc-outcome",
        "{}",
        run.output()
    );
    assert_eq!(outcome.get("command").text(), "upgrade", "{}", run.output());
    assert_eq!(
        outcome.get("data").get("upgrade").get("schema").text(),
        "dacc-upgrade",
        "{}",
        run.output()
    );
    outcome
}

pub fn data_of(outcome: &Json) -> &Json {
    outcome.get("data").get("upgrade")
}

/// Фикстура для потолка: `required` обязательных записей с how в `how_len`
/// байт и `quiet` записей без действия.
pub fn crowd(name: &str, required: usize, how_len: usize, quiet: usize) -> TempRepo {
    let mut records: Vec<(String, String, Option<&'static str>, String, String)> = Vec::new();
    for index in 0..required {
        records.push((
            format!("u-0-5-0-req-{index:03}"),
            "0.5.0".to_owned(),
            Some("Required"),
            format!("обязательная {index}"),
            format!("REQ{index:03}-{}", "я".repeat(how_len / 2)),
        ));
    }
    for index in 0..quiet {
        records.push((
            format!("u-0-6-0-quiet-{index:03}"),
            "0.6.0".to_owned(),
            Some("None"),
            format!("тихая {index} {}", "ж".repeat(80)),
            "never shown".to_owned(),
        ));
    }
    let borrowed: Vec<(&str, &str, Option<&str>, &str, &str)> = records
        .iter()
        .map(|(slug, to, action, subject, how)| {
            (&slug[..], &to[..], *action, &subject[..], &how[..])
        })
        .collect();
    repo_with(name, &borrowed)
}
