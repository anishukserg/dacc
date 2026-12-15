//! Синтаксис членов-шаблонов и их проекция (работа w-members-glob, ADR-2026-070): каждый знак вне
//! языка (`**`, `[`, `{`, `/`, пробел, `!` не первым, пустой шаблон, голый `!`) — отказ с причиной,
//! хотя бы один включающий обязателен, повтор элемента — отказ; шаблоны переходят в проекцию
//! `dacc.rules` как есть, а прежняя проекция с именами без знаков читается и пишется побайтно.
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{check_member, parse_rules, render_rules, Rule, PROJECTION_HEADER};
use std::path::Path;

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/member_probe.rs"]
mod member_probe;
use member_probe::{lines, Probe};

// --- отказы ---

fn refusal(members: &[&str]) -> String {
    Rule::new("r-size", lines(3))
        .with_members(members)
        .validate()
        .expect_err(&format!("{members:?} принято"))
}

/// Все отказы решения: других знаков нет, и каждый отказ называет элемент и причину.
#[test]
fn every_sign_outside_the_pattern_language_is_refused_with_its_reason() {
    for (member, needle) in [
        ("**", "`**`"),
        ("engine-**", "`**`"),
        ("a**b", "`**`"),
        ("***", "`**`"),
        ("engine-[ab]", "`[`"),
        ("engine-a]", "`]`"),
        ("engine-{a,b}", "`{`"),
        ("engine-a}", "`}`"),
        ("engine/core", "`/`"),
        ("engine/*", "`/`"),
        ("engine core", "` `"),
        ("engine\tcore", "not allowed"),
        ("engine.core", "`.`"),
        ("engine\\core", "`\\`"),
        ("engine,core", "`,`"),
        ("engine;core", "`;`"),
        ("engine-a!", "first"),
        ("en!gine", "first"),
        ("!!engine", "first"),
        ("!en!gine", "first"),
        ("engine-é", "`é`"),
        ("", "empty"),
        ("!", "nothing"),
    ] {
        let error = refusal(&["x", member]);
        assert!(error.contains("parameter `members`"), "{member:?}: {error}");
        assert!(error.contains("member name"), "{member:?}: {error}");
        assert!(error.contains(needle), "{member:?}: нет {needle}: {error}");
        if !member.is_empty() {
            assert!(
                error.contains(&format!("`{member}`")),
                "{member:?}: {error}"
            );
        }
        // Тот же отказ у одного элемента и у исключения: `!` перед негодным шаблоном его не спасает.
        if !member.starts_with('!') && !member.is_empty() {
            let excluded = format!("!{member}");
            let error = refusal(&["x", &excluded]);
            assert!(error.contains("member name"), "{excluded:?}: {error}");
        }
    }
}

/// Решение 2: хотя бы один включающий. Только исключения — отказ, пустой список — по-прежнему
/// «все члены».
#[test]
fn at_least_one_include_is_required_and_an_empty_list_still_means_all_members() {
    for members in [&["!engine-*"][..], &["!a", "!b"], &["!*"]] {
        let error = refusal(members);
        assert!(error.contains("no include"), "{members:?}: {error}");
    }
    assert!(Rule::new("r-size", lines(3)).validate().is_ok());
    assert!(Rule::new("r-size", lines(3))
        .with_members(&["*", "!engine-*"])
        .validate()
        .is_ok());
    let probe = Probe::new();
    // Пусто — правило действует в любом члене.
    assert!(probe.applies(&[], "engine-core"));
    assert!(probe.applies(&[], "app"));
}

/// Повтор элемента — отказ, как раньше: тот же текст дважды. Включающий и исключающий с общим
/// шаблоном — разные элементы, и повтором они не считаются.
#[test]
fn an_element_written_twice_is_refused() {
    for members in [
        &["a", "a"][..],
        &["engine-*", "engine-*"],
        &["*", "!x", "!x"],
        &["a", "b", "a"],
    ] {
        let error = refusal(members);
        assert!(error.contains("twice"), "{members:?}: {error}");
    }
    assert!(Rule::new("r-size", lines(3))
        .with_members(&["engine-*", "tool-*", "!engine-*"])
        .validate()
        .is_ok());
}

/// Отказ шаблона виден и в вердикте крейта: правило не молчит, а называет охват негодным.
#[test]
fn a_bad_pattern_is_an_error_of_the_crate_verdict_not_silence() {
    let probe = Probe::new();
    let rule = Rule::new("r-size", lines(3)).with_members(&["engine-**"]);
    let verdict = check_member(
        Some("engine-core"),
        &probe.0 .0,
        Path::new("src/lib.rs"),
        &[rule],
        &[],
    );
    assert_eq!(verdict.errors.len(), 1, "{:?}", verdict.errors);
    assert!(
        verdict.errors[0].starts_with(".: r-size: invalid reach (parameter `members`:"),
        "{:?}",
        verdict.errors
    );
}

/// Без имени крейта правило с шаблонами членов отказывает, как и с именами.
#[test]
fn a_rule_with_member_patterns_still_refuses_a_crate_without_a_name() {
    let probe = Probe::new();
    let rule = Rule::new("r-size", lines(3)).with_members(&["*", "!engine-*"]);
    let verdict = check_member(None, &probe.0 .0, Path::new("src/lib.rs"), &[rule], &[]);
    assert_eq!(
        verdict.errors,
        [".: r-size: the rule is limited to members, and the name of this crate is unknown — call check_member with the member name"]
    );
}

// --- проекция ---

fn text(body: &str) -> String {
    format!("{PROJECTION_HEADER}\n{body}")
}

/// Шаблоны лежат в проекции как есть: `*`, `?` и `!` не экранируются и не путаются ни с ключами,
/// ни с запятой параметров и точкой с запятой списка.
#[test]
fn patterns_are_carried_through_the_projection_as_they_are() {
    for line in [
        "r-size\tfile-lines\tlimit=500,test_limit=500,members=engine-*;!engine-wal\n",
        "r-size\tfile-lines\tlimit=500,test_limit=500,members=*;!engine-*;!?-core\n",
        "r-size\tfile-lines\tlimit=500,test_limit=500,members=?ngine-?;*-core\n",
        "r-size\tfile-lines\tlimit=500,test_limit=500,members=*;!engine-*,scope=**;!src/gen/**\n",
        "r-mod\tno-mod-rs\tmembers=*;!engine-*\n",
        "r-pub\tpub-mod-count\tmax=22,members=app-*;engine-*\n",
        "r-env\tforbidden-pattern\tpattern=std::env::var,scope=src/**;!src/gen/**,production_only=true,members=*;!engine-*\n",
    ] {
        let rules = parse_rules(&text(line)).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(render_rules(&rules), text(line), "{line}");
        // Ключ `members` читается раньше областей и мер: список не просочился в соседние поля.
        assert!(!rules[0].members.is_empty(), "{line}");
        assert!(
            rules[0].members.iter().all(|m| !m.contains(',') && !m.contains('=')),
            "{:?}",
            rules[0].members
        );
    }
    let rules = parse_rules(&text(
        "r-size\tfile-lines\tlimit=500,test_limit=500,members=*;!engine-*,scope=**;!src/gen/**\n",
    ))
    .expect("parses");
    assert_eq!(rules[0].members, ["*", "!engine-*"]);
    assert_eq!(rules[0].scope, ["**", "!src/gen/**"]);
    assert_eq!(rules[0].measure, lines(500));
}

/// Построенное руками правило пишется теми же байтами, что читает разбор.
#[test]
fn a_hand_built_rule_renders_the_projection_line_and_parses_back_equal() {
    let rule = Rule::new("r-size", lines(500))
        .with_members(&["engine-*", "tool-?", "!engine-wal"])
        .with_scope(&["src/**"]);
    let rendered = render_rules(std::slice::from_ref(&rule));
    assert_eq!(
        rendered,
        text("r-size\tfile-lines\tlimit=500,test_limit=500,members=engine-*;tool-?;!engine-wal,scope=src/**\n")
    );
    assert_eq!(parse_rules(&rendered), Ok(vec![rule]));
}

/// Прежняя проекция с именами без знаков читается и пишется побайтно как раньше.
#[test]
fn an_old_projection_with_plain_names_is_read_and_written_byte_for_byte() {
    let old = text(
        "r-size\tfile-lines\tlimit=500,test_limit=1000,members=core;query-engine,scope=src/query/**;!src/query/gen/**\n\
         r-mod\tno-mod-rs\tmembers=app_core\n\
         r-pub\tpub-mod-count\tmax=22,members=a-b;c_d;e1\n",
    );
    let rules = parse_rules(&old).expect("an old projection parses");
    assert_eq!(rules[0].members, ["core", "query-engine"]);
    assert_eq!(rules[1].members, ["app_core"]);
    assert_eq!(rules[2].members, ["a-b", "c_d", "e1"]);
    assert_eq!(render_rules(&rules), old);
}

/// Негодный шаблон в проекции — отказ чтения с номером строки, а не молчаливое «любой».
#[test]
fn a_bad_pattern_in_a_projection_is_refused_with_the_line() {
    let head = "r\tfile-lines\tlimit=1,test_limit=1";
    for (tail, needle) in [
        (",members=engine-**", "`**`"),
        (",members=engine/core", "`/`"),
        (",members=!engine-*", "no include"),
        (",members=a;!", "nothing"),
        (",members=a;a", "twice"),
        (",members=a;;b", "empty element"),
        (",members=", "parameter `members`"),
        (",members=a!b", "first"),
    ] {
        let line = format!("{head}{tail}\n");
        let error = parse_rules(&text(&line)).expect_err(&line);
        assert!(error.starts_with("line 2:"), "{line}: {error}");
        assert!(error.contains(needle), "{line}: нет {needle}: {error}");
    }
}
