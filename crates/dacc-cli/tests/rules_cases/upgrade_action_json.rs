//! Машинный ответ `cargo dacc upgrade` (решение 76, работа w-upgrade-action): в
//! `data.upgrade` исхода у каждой записи есть `action`, how показан у всех
//! обязательных или ни у одной (`how_shown`), а потолок читающих команд держится вместе
//! с конвертом исхода.

use crate::common;

use common::json::Json;
use common::upgrade::{crowd, data_of, mixed, outcome_of, LIMIT};

/// В JSON каждая запись несёт `action`; how — у обязательных, у остальных
/// `null`; поля исхода прежние, а усечение названо полями `shown`, `total`,
/// `truncated`.
#[test]
fn json_gives_every_record_its_action() {
    let repo = mixed("upgrade-action-json");
    let run = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.8.0",
        "--format",
        "json",
    ]);
    let outcome = outcome_of(&run);
    assert_eq!(
        outcome.keys(),
        [
            "schema", "command", "ok", "verdict", "code", "reason", "fix", "next", "changed",
            "data"
        ]
    );
    let data = data_of(&outcome);
    assert_eq!(data.get("from").text(), "0.0.1");
    assert_eq!(data.get("to").text(), "0.8.0");
    assert_eq!(data.get("required").number(), Some(2));
    assert_eq!(data.get("other").number(), Some(2));
    let steps = data.get("steps");
    assert_eq!(
        steps.column("id"),
        [
            "u-0-7-0-old",
            "u-0-8-0-must",
            "u-0-7-0-quiet",
            "u-0-8-0-calm"
        ]
    );
    assert_eq!(
        steps.column("action"),
        ["Unmarked", "Required", "None", "None"]
    );
    let how: Vec<&Json> = steps.list().iter().map(|step| step.get("how")).collect();
    assert_eq!(how[0].text(), "HOW-OLD do this");
    assert_eq!(how[1].text(), "HOW-MUST do that");
    assert_eq!(how[2], &Json::Null);
    assert_eq!(how[3], &Json::Null);
    assert_eq!(data.get("shown").number(), Some(4));
    assert_eq!(data.get("total").number(), Some(4));
    assert_eq!(data.get("truncated"), &Json::Bool(false));
    assert_eq!(data.get("how_shown"), &Json::Bool(true));
    // Другой вывод, кроме исхода, в машинном ответе не печатается.
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
}

/// Машинный ответ укладывается в тот же потолок вместе с конвертом исхода,
/// остаётся одним разбираемым объектом и называет усечение полями.
#[test]
fn the_json_answer_keeps_the_ceiling_and_names_the_cut() {
    let repo = crowd("upgrade-action-json-cut", 4, 1000, 120);
    let run = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.6.0",
        "--format",
        "json",
    ]);
    assert!(run.stdout.len() <= LIMIT, "{}", run.stdout.len());
    let outcome = outcome_of(&run);
    let data = data_of(&outcome);
    assert_eq!(data.get("required").number(), Some(4));
    assert_eq!(data.get("other").number(), Some(120));
    assert_eq!(data.get("total").number(), Some(124));
    assert_eq!(data.get("truncated"), &Json::Bool(true));
    assert_eq!(data.get("how_shown"), &Json::Bool(true));
    let shown = data.get("shown").number().unwrap_or(0);
    assert!((4..124).contains(&shown), "{shown}");
    assert_eq!(data.get("steps").list().len(), shown);
    assert_eq!(data.get("steps").column("action")[..4], ["Required"; 4]);
    for step in &data.get("steps").list()[..4] {
        assert!(step.get("how").text().starts_with("REQ"), "{step:?}");
    }
    let full = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.6.0",
        "--format",
        "json",
        "--full",
    ]);
    let everything = outcome_of(&full);
    let all = data_of(&everything);
    assert_eq!(all.get("steps").list().len(), 124);
    assert_eq!(all.get("truncated"), &Json::Bool(false));
    assert_eq!(all.get("how_shown"), &Json::Bool(true));
}

/// Сжатый машинный ответ: how у обязательных `null`, `how_shown` ложно и
/// `truncated` истинно, хотя все записи названы; `--full` возвращает how.
#[test]
fn the_compact_json_answer_says_that_how_is_not_shown() {
    let repo = crowd("upgrade-action-json-compact", 12, 1500, 3);
    let run = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.6.0",
        "--format",
        "json",
    ]);
    assert!(run.stdout.len() <= LIMIT, "{}", run.stdout.len());
    let outcome = outcome_of(&run);
    let data = data_of(&outcome);
    assert_eq!(data.get("how_shown"), &Json::Bool(false));
    assert_eq!(data.get("truncated"), &Json::Bool(true));
    assert_eq!(data.get("shown").number(), Some(15));
    assert_eq!(data.get("total").number(), Some(15));
    assert_eq!(data.get("required").number(), Some(12));
    for step in data.get("steps").list() {
        assert_eq!(step.get("how"), &Json::Null, "{step:?}");
    }
    assert_eq!(data.get("steps").column("action")[..12], ["Required"; 12]);
    let full = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.6.0",
        "--format",
        "json",
        "--full",
    ]);
    let everything = outcome_of(&full);
    let all = data_of(&everything);
    assert_eq!(all.get("how_shown"), &Json::Bool(true));
    assert_eq!(all.get("truncated"), &Json::Bool(false));
    assert!(all.get("steps").list()[11]
        .get("how")
        .text()
        .starts_with("REQ011-"));
}

/// Сжатый машинный ответ, где не помещаются и строки обязательных, режет их
/// хвост и по-прежнему укладывается в потолок.
#[test]
fn the_compact_json_answer_cuts_required_lines_when_they_do_not_fit() {
    let repo = crowd("upgrade-action-json-lines-cut", 200, 100, 5);
    let run = repo.tool(&[
        "upgrade",
        "--registry",
        "0.0.1",
        "0.6.0",
        "--format",
        "json",
    ]);
    assert!(run.stdout.len() <= LIMIT, "{}", run.stdout.len());
    let outcome = outcome_of(&run);
    let data = data_of(&outcome);
    assert_eq!(data.get("how_shown"), &Json::Bool(false));
    assert_eq!(data.get("truncated"), &Json::Bool(true));
    let shown = data.get("shown").number().unwrap_or(0);
    assert!((1..200).contains(&shown), "{shown}");
    assert_eq!(data.get("total").number(), Some(205));
    assert_eq!(data.get("steps").list().len(), shown);
}
