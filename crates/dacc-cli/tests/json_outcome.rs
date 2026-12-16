//! Машинный контракт исхода команды (ADR-2026-064, работа w-json-everywhere):
//! каждая команда отвечает `--format json`, и последняя строка стандартного
//! вывода — один объект `dacc-outcome` с вердиктом, кодом, причиной,
//! исправлением, следующим шагом и изменёнными файлами. Таблица команд одна на
//! человеческую справку и на `help --format json`.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 11 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::map_unwrap_or, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 8 мест на 2026-12-15")]
#![expect(clippy::unnecessary_wraps, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 5 мест на 2026-12-15"
)]

mod common;
mod work_support;

use common::{Run, TempRepo};
use work_support::*;

/// Разобранное значение JSON: ровно столько, сколько нужно проверке контракта.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Text(String),
    List(Vec<Json>),
    /// Поля в порядке записи: порядок полей — часть контракта.
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> &Json {
        match self {
            Json::Object(fields) => fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
                .unwrap_or_else(|| panic!("no field {key:?} in {self:?}")),
            other => panic!("{other:?} is not an object"),
        }
    }

    fn keys(&self) -> Vec<&str> {
        match self {
            Json::Object(fields) => fields.iter().map(|(name, _)| name.as_str()).collect(),
            other => panic!("{other:?} is not an object"),
        }
    }

    fn text(&self) -> &str {
        match self {
            Json::Text(text) => text,
            other => panic!("{other:?} is not a string"),
        }
    }

    fn list(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            other => panic!("{other:?} is not an array"),
        }
    }

    fn flag(&self) -> bool {
        match self {
            Json::Bool(value) => *value,
            other => panic!("{other:?} is not a boolean"),
        }
    }

    fn is_null(&self) -> bool {
        *self == Json::Null
    }
}

/// Разбор одного значения JSON; хвост после значения — ошибка.
fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader {
        text: text.as_bytes(),
        at: 0,
    };
    let value = reader.value()?;
    match reader.peek() {
        None => Ok(value),
        Some(_) => Err(format!("trailing text at {}", reader.at)),
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    fn eat(&mut self, expected: u8) -> Result<(), String> {
        if self.peek() != Some(expected) {
            return Err(format!("expected {} at {}", expected as char, self.at));
        }
        self.at += 1;
        Ok(())
    }

    /// Закрывающий знак контейнера, если он следующий.
    fn end(&mut self, close: u8) -> bool {
        let found = self.peek() == Some(close);
        self.at += usize::from(found);
        found
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            Some(b'{') => {
                self.at += 1;
                let mut fields = Vec::new();
                while !self.end(b'}') {
                    if !fields.is_empty() {
                        self.eat(b',')?;
                    }
                    let name = self.string()?;
                    self.eat(b':')?;
                    fields.push((name, self.value()?));
                }
                Ok(Json::Object(fields))
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                while !self.end(b']') {
                    if !items.is_empty() {
                        self.eat(b',')?;
                    }
                    items.push(self.value()?);
                }
                Ok(Json::List(items))
            }
            Some(b'"') => self.string().map(Json::Text),
            _ => self.scalar(),
        }
    }

    fn scalar(&mut self) -> Result<Json, String> {
        let rest = &self.text[self.at..];
        for (word, value) in [
            ("true", Json::Bool(true)),
            ("false", Json::Bool(false)),
            ("null", Json::Null),
        ] {
            if rest.starts_with(word.as_bytes()) {
                self.at += word.len();
                return Ok(value);
            }
        }
        let len = rest
            .iter()
            .take_while(|c| c.is_ascii_digit() || b"+-.eE".contains(c))
            .count();
        self.at += len;
        // Числа справки читаются как текст: проверке контракта их значение не нужно.
        Ok(Json::Text(
            String::from_utf8_lossy(&rest[..len]).into_owned(),
        ))
    }

    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut out = Vec::new();
        loop {
            let c = *self.text.get(self.at).ok_or("unterminated string")?;
            self.at += 1;
            match c {
                b'"' => return String::from_utf8(out).map_err(|e| e.to_string()),
                b'\\' => {
                    let escaped = *self.text.get(self.at).ok_or("unterminated escape")?;
                    self.at += 1;
                    match escaped {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'u' => {
                            let hex = String::from_utf8_lossy(&self.text[self.at..self.at + 4]);
                            let code = u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
                            self.at += 4;
                            let ch = char::from_u32(code).ok_or("bad \\u escape")?;
                            out.extend(ch.to_string().bytes());
                        }
                        other => out.push(other),
                    }
                }
                c if c < 0x20 => return Err("raw control character".to_owned()),
                c => out.push(c),
            }
        }
    }
}

/// Порядок полей исхода — часть контракта.
const OUTCOME_KEYS: [&str; 10] = [
    "schema", "command", "ok", "verdict", "code", "reason", "fix", "next", "changed", "data",
];

/// Последняя строка вывода — объект `dacc-outcome` с верной формой; `verdict`
/// и `ok` согласованы, `code` и `reason` пусты ровно у успеха.
fn outcome(run: &Run, command: &str, verdict: &str) -> Json {
    let last = run.stdout.lines().last().unwrap_or("");
    let json = parse(last).unwrap_or_else(|problem| {
        panic!(
            "the last line is not JSON ({problem}): {last:?}\n{}",
            run.output()
        )
    });
    assert_eq!(json.keys(), OUTCOME_KEYS, "{last}");
    assert_eq!(json.get("schema").text(), "dacc-outcome", "{last}");
    assert_eq!(json.get("command").text(), command, "{last}");
    assert_eq!(json.get("verdict").text(), verdict, "{last}");
    assert_eq!(json.get("ok").flag(), verdict == "OK", "{last}");
    assert_eq!(json.get("code").is_null(), verdict == "OK", "{last}");
    assert_eq!(json.get("reason").is_null(), verdict == "OK", "{last}");
    changed(&json);
    json.get("data").keys();
    json
}

fn changed(json: &Json) -> Vec<&str> {
    json.get("changed").list().iter().map(Json::text).collect()
}

const BASED: &str = "Dacc-Work: w-001\n";

/// Удачный коммит работы: `next` называет приземление, `changed` — пути,
/// `data.sha` — созданный коммит.
#[test]
fn a_commit_answers_ok_with_sha_next_and_changed_paths() {
    let repo = planned_repo("outcome-commit-ok");
    repo.write("new.txt", "new\n");
    let run = commit_json(
        &repo,
        &format!("[FIX](cli): правка\n\n{BASED}"),
        &["new.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let json = outcome(&run, "commit", "OK");
    assert!(json.get("fix").is_null());
    assert_eq!(json.get("next").text(), "cargo dacc work land w-001");
    assert_eq!(changed(&json), ["new.txt"]);
    let sha = json.get("data").get("sha").text();
    assert!(repo.git(&["rev-parse", "HEAD"]).starts_with(sha), "{sha}");
}

/// Отказ коммита: код первой причины проверки, `fix` с трейлером, `next` пуст.
#[test]
fn a_refused_commit_answers_code_reason_and_fix() {
    let repo = planned_repo("outcome-commit-refused");
    repo.write("new.txt", "new\n");
    let run = commit_json(&repo, "[FIX](cli): без основания\n", &["new.txt"]);
    assert_eq!(run.code, 4, "{}", run.output());
    let json = outcome(&run, "commit", "REFUSED");
    assert_eq!(json.get("code").text(), "basis-trailer-missing");
    assert!(json.get("reason").text().contains("Dacc-Work"), "{json:?}");
    assert!(json.get("fix").text().contains("Dacc-Work: <w-slug>"));
    assert!(json.get("next").is_null());
    assert!(changed(&json).is_empty());
}

/// Допуск работы: событие `started` коммитится, ответ допуска — в `data`.
#[test]
fn work_next_answers_ok_with_the_admitted_work() {
    let repo = planned_repo("outcome-work-next");
    let run = repo.tool(&["work", "next", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let json = outcome(&run, "work next", "OK");
    assert!(json.get("next").text().contains("work land w-001"));
    assert_eq!(changed(&json), ["doc/journal.toml"]);
    let id = json.get("data").get("admitted").get("work").get("id");
    assert_eq!(id.text(), "w-001");
}

/// Приземление: исход несёт приземлённую работу и следующий шаг ритуала.
#[test]
fn a_landing_answers_ok_with_the_landed_work() {
    let repo = planned_repo("outcome-work-land");
    minimal_crate(&repo);
    commit_base(&repo, "[CHORE](cli): минимальный крейт", "w-001");
    // Крейт пополнил корень; приземляется следующий, не корневой коммит.
    repo.commit_work("[CHORE](cli): коммит работы", "w-001");
    let run = repo.tool(&["work", "land", "w-001", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let json = outcome(&run, "work land", "OK");
    assert_eq!(json.get("next").text(), "cargo dacc work next");
    assert_eq!(changed(&json), ["doc/journal.toml"]);
    let landed = json.get("data").get("landed");
    assert_eq!(landed.get("work").text(), "w-001");
    assert_eq!(landed.get("commit").text().len(), 40);
}

/// Срез с незавершённой работой не закрывается: отказ называет работу в `fix`.
#[test]
fn slice_close_answers_refused_with_the_work_to_land() {
    let repo = planned_repo("outcome-slice-close");
    let run = repo.tool(&["slice", "close", "s-001", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let json = outcome(&run, "slice close", "REFUSED");
    assert_eq!(json.get("code").text(), "slice-unfinished");
    assert!(json.get("reason").text().contains("w-001"), "{json:?}");
    assert!(json
        .get("fix")
        .text()
        .starts_with("cargo dacc work land w-"));
    assert!(json.get("next").is_null());
}

/// Снимок рабочего пространства: исход называет записанный файл.
#[test]
fn emit_workspace_answers_ok_with_the_written_file() {
    let repo = TempRepo::new("outcome-emit-workspace");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Alpha.\n");
    let run = repo.tool(&["emit", "workspace", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let json = outcome(&run, "emit workspace", "OK");
    assert_eq!(changed(&json), ["doc/workspace.tsv"]);
    assert!(json.get("fix").is_null());

    // Проверка свежести ничего не меняет.
    let check = repo.tool(&["emit", "workspace", "--check", "--format", "json"]);
    assert_eq!(check.code, 0, "{}", check.output());
    assert!(changed(&outcome(&check, "emit workspace", "OK")).is_empty());
}

/// Отказ калитки — FAIL: шаг в причине, команда исправления в `fix`, структура
/// калитки остаётся отдельной строкой, которую читает хук pre-commit.
#[test]
fn a_gate_failure_answers_fail_with_the_fix() {
    let repo = TempRepo::new("outcome-gate-fail");
    repo.write("AGENTS.md", "# Agent directives\n\nстарое\n");
    let run = repo.tool(&["gate", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let json = outcome(&run, "gate", "FAIL");
    assert!(
        json.get("reason").text().starts_with("directives"),
        "{json:?}"
    );
    assert_eq!(
        json.get("fix").text(),
        "cargo dacc emit all, and name the regenerated file among the commit paths"
    );
    assert!(json.get("next").is_null());
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("{\"ok\":false")),
        "the structured gate line is kept for the hook:\n{}",
        run.output()
    );
}

/// Проверка сообщения: отказ несёт код первой причины и её исправление.
#[test]
fn msg_check_answers_refused_with_the_first_problem() {
    let repo = planned_repo("outcome-msg-check");
    let file = repo.outside("message.txt", "[FIX](cli): без основания\n");
    let path = file.to_str().expect("путь в UTF-8");
    let run = repo.tool(&["msg-check", "--format", "json", path]);
    assert_eq!(run.code, 1, "{}", run.output());
    let json = outcome(&run, "msg-check", "REFUSED");
    assert_eq!(json.get("code").text(), "basis-trailer-missing");
    assert!(json.get("fix").text().contains("Dacc-Work: <w-slug>"));

    let good = repo.outside("good.txt", &format!("[FIX](cli): с основанием\n\n{BASED}"));
    let good = good.to_str().expect("путь в UTF-8");
    let ok = repo.tool(&["msg-check", "--format", "json", good]);
    assert_eq!(ok.code, 0, "{}", ok.output());
    outcome(&ok, "msg-check", "OK");
}

/// Отказ команды доступа — по-прежнему ответ данных `dacc-error`, но теперь с
/// полями `fix` и `next`.
#[test]
fn access_refusals_gain_fix_and_next() {
    let repo = planned_repo("outcome-access-refusal");
    let run = repo.tool(&["show", "w-999", "--format", "json"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let json = parse(run.stdout.lines().last().unwrap_or("")).expect("JSON");
    assert_eq!(json.get("schema").text(), "dacc-error");
    assert!(json.get("legitimate").flag());
    assert_eq!(json.get("code").text(), "record-not-found");
    assert_eq!(json.get("fix").text(), "cargo dacc find <text>");
    assert!(json.get("next").is_null());
}

/// Команды, которые разбирает `main`: справка обязана назвать каждую.
#[rustfmt::skip]
const DISPATCHED: [&str; 32] = [
    "init", "commit", "map", "where", "emit", "ls", "show", "refs", "find", "brief", "state", "status",
    "board", "drift", "conformance", "survey", "msg-check", "gate", "push-check", "hook", "hooks", "work",
    "slice", "review", "journal", "metrics", "upgrade", "rules", "digest", "run", "help", "version",
];

fn listed_by_help(run: &Run) -> Vec<(String, Json)> {
    let help = parse(run.stdout.trim()).unwrap_or_else(|p| panic!("{p}\n{}", run.output()));
    help.get("commands")
        .list()
        .iter()
        .map(|entry| (entry.get("command").text().to_owned(), entry.clone()))
        .collect()
}

/// Команды человеческой справки: строки `  cargo dacc <имя> …`.
fn listed_by_usage(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  cargo dacc "))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// Справка в машинном формате называет все команды `main` с использованием,
/// мутированием, классом стоимости и назначением; человеческая справка берёт
/// тот же перечень из той же таблицы.
#[test]
fn help_lists_every_dispatched_command_from_the_same_table() {
    let repo = TempRepo::new("outcome-help");
    let help = repo.tool(&["help", "--format", "json"]);
    assert_eq!(help.code, 0, "{}", help.output());
    let commands = listed_by_help(&help);
    let names: Vec<&str> = commands.iter().map(|(name, _)| name.as_str()).collect();
    for command in DISPATCHED {
        assert!(names.contains(&command), "help omits {command}: {names:?}");
    }
    for name in &names {
        assert!(DISPATCHED.contains(name), "help lists unknown {name}");
    }
    for (name, entry) in &commands {
        for field in ["usage", "cost", "purpose", "answer"] {
            assert!(!entry.get(field).text().is_empty(), "{name} {field}");
        }
    }
    let mutating: Vec<&str> = commands
        .iter()
        .filter(|(_, entry)| entry.get("mutates").flag())
        .map(|(name, _)| name.as_str())
        .collect();
    for name in [
        "init", "commit", "work", "slice", "journal", "emit", "hooks",
    ] {
        assert!(mutating.contains(&name), "{name} mutates");
    }
    for name in ["map", "status", "gate", "run", "msg-check", "metrics"] {
        assert!(!mutating.contains(&name), "{name} is read-only");
    }

    let usage = repo.tool(&["--help"]);
    assert_eq!(usage.code, 0, "{}", usage.output());
    let mut from_usage = listed_by_usage(&usage.stdout);
    let mut from_help: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    from_usage.sort();
    from_help.sort();
    assert_eq!(
        from_usage, from_help,
        "USAGE and help --format json drifted"
    );
}

/// Каждая названная справкой команда действительно разбирается `main`: негодный
/// флаг даёт отказ самой команды, а не «unknown command».
#[test]
fn every_listed_command_is_dispatched() {
    let repo = TempRepo::new("outcome-dispatch");
    let help = repo.tool(&["help", "--format", "json"]);
    for (name, _) in listed_by_help(&help) {
        let run = repo.tool(&[&name, "--no-such-flag"]);
        assert!(
            !run.output().contains("unknown command"),
            "{name} is not dispatched:\n{}",
            run.output()
        );
    }
}
