//! Тестовые пути правила (работа w-rule-test-paths, ADR-2026-068): поле `tests` в проекции и в
//! правиле, собранном руками, закрытый перечень мер, которые его берут, и ручки ослабления.

use crate::{
    check_member, parse_rules, render_rules, Loosening, MeasureBuf, Rule, PROJECTION_HEADER,
};
use std::path::Path;

fn text(body: &str) -> String {
    format!("{PROJECTION_HEADER}\n{body}")
}

fn size() -> MeasureBuf {
    MeasureBuf::parse("file-lines", "limit=500,test_limit=1000").expect("a valid measure")
}

fn pattern(kind: &str, production_only: bool) -> MeasureBuf {
    let params = match kind {
        "forbidden-pattern" => format!("pattern=Rc,scope=src/**,production_only={production_only}"),
        "marker-near" => format!(
            "pattern=unsafe {{,marker=SAFETY:,window=2,scope=src/**,production_only={production_only}"
        ),
        _ => format!(
            "pattern=unsafe {{,scope=src/**,production_only={production_only},mode=exact"
        ),
    };
    MeasureBuf::parse(kind, &params).expect("a valid measure")
}

const PATTERNS: [&str; 3] = ["forbidden-pattern", "marker-near", "pattern-inventory"];

// --- проекция ---

/// Тестовые пути стоят в колонке параметров после параметров меры, членов и области; в тексте
/// порядок любой, при выводе — этот.
#[test]
fn tests_follow_the_measure_members_and_scope_in_the_projection() {
    let line = "r-size\tfile-lines\tlimit=500,test_limit=1000,members=core,scope=src/**,tests=**/tests_*.rs;**/*_tests/**\n";
    let rules = parse_rules(&text(line)).expect("a projection with tests parses");
    assert_eq!(rules[0].measure, size());
    assert_eq!(rules[0].tests, ["**/tests_*.rs", "**/*_tests/**"]);
    assert_eq!(render_rules(&rules), text(line));

    let shuffled = text(
        "r-size\tfile-lines\ttests=**/test_*.rs,scope=src/**,test_limit=1000,members=core,limit=500\n",
    );
    assert_eq!(
        render_rules(&parse_rules(&shuffled).expect("parses")),
        text("r-size\tfile-lines\tlimit=500,test_limit=1000,members=core,scope=src/**,tests=**/test_*.rs\n")
    );
    // Мера без параметров: поле — единственное в колонке.
    let bare = text("r-loc\ttest-locality\ttests=**/test_*.rs\n");
    let rules = parse_rules(&bare).expect("parses");
    assert_eq!(rules[0].measure, MeasureBuf::TestLocality);
    assert_eq!(render_rules(&rules), bare);
    // Мера с областью: `scope` остаётся параметром меры, `tests` — полем правила.
    let own = text(
        "r-env\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true,tests=**/test_*.rs\n",
    );
    let rules = parse_rules(&own).expect("parses");
    assert!(rules[0].scope.is_empty());
    assert_eq!(rules[0].tests, ["**/test_*.rs"]);
    assert_eq!(render_rules(&rules), own);
}

/// Пустого списка нет: пустое поле — отсутствие ключа, и у него одна запись.
#[test]
fn an_empty_tests_value_is_refused_and_the_empty_field_is_the_absent_key() {
    let error = parse_rules(&text("r\tfile-lines\tlimit=1,test_limit=1,tests=\n"))
        .expect_err("an empty value");
    assert!(
        error.contains("parameter `tests` is empty") && error.contains("leave it out"),
        "{error}"
    );
    let error = parse_rules(&text(
        "r\tfile-lines\tlimit=1,test_limit=1,tests=**/a.rs,tests=**/b.rs\n",
    ))
    .expect_err("a duplicate key");
    assert!(error.contains("duplicate parameter `tests`"), "{error}");
    let plain = Rule::new("r", size()).with_tests(&[]);
    assert_eq!(
        render_rules(&[plain]),
        text("r\tfile-lines\tlimit=500,test_limit=1000\n")
    );
}

/// Исключение отказывает: поле только прибавляет к встроенному; шаблон разбирается тем же языком.
#[test]
fn an_exclusion_or_a_bad_glob_in_tests_is_refused() {
    for (value, needle) in [
        ("!**/gen/**", "an exclusion"),
        ("**/tests_*.rs;!**/gen/**", "an exclusion"),
        ("**/tests_*.rs;a b", "whitespace"),
        ("src//a.rs", "empty segment"),
        ("../a.rs", "not allowed"),
        ("**/[ab].rs", "reserved character"),
    ] {
        let line = format!("r\tfile-lines\tlimit=1,test_limit=1,tests={value}\n");
        let error = parse_rules(&text(&line)).expect_err(value);
        assert!(
            error.starts_with("line 2:") && error.contains("parameter `tests`"),
            "{value}: {error}"
        );
        assert!(error.contains(needle), "{value}: {error}");
    }
}

// --- кто берёт поле ---

/// Различающие тесты меры поле берут; прочие отказывают в проекции, в `Rule::validate` и в проверке
/// крейта одним и тем же сообщением.
#[test]
fn only_the_measures_that_tell_tests_apart_take_the_field() {
    let glob = ["**/test_*.rs"];
    for measure in [size(), MeasureBuf::TestLocality] {
        let rule = Rule::new("r", measure).with_tests(&glob);
        assert_eq!(rule.validate(), Ok(()), "{rule:?}");
    }
    for kind in PATTERNS {
        let rule = Rule::new("r", pattern(kind, true)).with_tests(&glob);
        assert_eq!(rule.validate(), Ok(()), "{kind}");
    }
    let refused = [
        MeasureBuf::parse("file-bytes", "limit=10").expect("valid"),
        MeasureBuf::NoModRs,
        MeasureBuf::NoPartFiles,
        MeasureBuf::NoNumberedParts,
        MeasureBuf::PubModCount { max: 3 },
        MeasureBuf::parse("required-attr", "attr=#![forbid(unsafe_code)]").expect("valid"),
        MeasureBuf::LintsInherited,
        MeasureBuf::parse("acyclic", "kinds=normal").expect("valid"),
        MeasureBuf::parse("build-scripts", "allowed=a").expect("valid"),
        MeasureBuf::parse("banned-edges", "from=a,to=b,kinds=,reason=r").expect("valid"),
    ];
    for measure in refused {
        let kind = measure.kind();
        let rule = Rule::new("r", measure).with_tests(&glob);
        let error = rule.validate().expect_err(kind);
        assert!(
            error.starts_with("parameter `tests`: the measure")
                && error.contains(&format!("`{kind}`"))
                && error.contains("takes no test paths"),
            "{kind}: {error}"
        );
        // Тот же отказ у разбора проекции: поле не молчит ни у какой меры.
        let params = match kind {
            "no-mod-rs" | "no-part-files" | "no-numbered-parts" | "lints-inherited" => {
                String::new()
            }
            _ => format!("{},", rule.measure.params()),
        };
        let line = format!("r\t{kind}\t{params}tests=**/test_*.rs\n");
        let projected = parse_rules(&text(&line)).expect_err(&line);
        assert!(projected.contains(&error), "{kind}: {projected}");
    }
}

/// Мера с шаблоном берёт поле только при `production_only`: иначе она ищет в тестах тоже, и
/// шаблоны ничего не меняли бы.
#[test]
fn a_pattern_measure_takes_the_field_only_when_it_skips_test_code() {
    for kind in PATTERNS {
        let rule = Rule::new("r", pattern(kind, false)).with_tests(&["**/test_*.rs"]);
        let error = rule.validate().expect_err(kind);
        assert!(
            error.contains(&format!("the measure `{kind}` searches test code too"))
                && error.contains("`production_only` is false"),
            "{kind}: {error}"
        );
        let line = format!("r\t{kind}\t{},tests=**/test_*.rs\n", rule.measure.params());
        assert!(parse_rules(&text(&line)).is_err(), "{kind}");
    }
}

/// Правило, собранное руками, не обходит проверку: `check_member` отказывает его сообщением вердикта,
/// а не молчит и не судит по полю, которое мера не берёт.
#[test]
fn a_hand_built_rule_with_a_refused_field_fails_the_check() {
    let dir = std::env::temp_dir().join(format!("dacc-test-paths-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).expect("a temp dir");
    std::fs::write(dir.join("src/lib.rs"), "").expect("a file");
    let rules = [Rule::new("r-mod", MeasureBuf::NoModRs).with_tests(&["**/test_*.rs"])];
    let verdict = check_member(Some("core"), &dir, Path::new("src/lib.rs"), &rules, &[]);
    std::fs::remove_dir_all(&dir).expect("the temp dir is removed");
    assert_eq!(verdict.errors.len(), 1, "{:?}", verdict.errors);
    assert!(
        verdict.errors[0]
            .starts_with(".: r-mod: invalid tests (parameter `tests`: the measure `no-mod-rs`")
            && verdict.errors[0].ends_with("— fix the test paths of the rule"),
        "{:?}",
        verdict.errors
    );
}

// --- ручки ---

fn knobs(old: &Rule, new: &Rule) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|Loosening { knob, detail }| format!("{knob}: {detail}"))
        .collect()
}

fn tested(globs: &[&str]) -> Rule {
    Rule::new("r", size()).with_tests(globs)
}

/// Больше тестовых файлов — правило судит меньше производственного кода, то есть мягче: каждый
/// добавленный шаблон — ручка, и переход от пустого поля к списку тоже.
#[test]
fn an_added_glob_loosens_one_knob_per_glob() {
    let base = tested(&["**/tests_*.rs"]);
    assert_eq!(
        knobs(&base, &tested(&["**/tests_*.rs", "**/test_*.rs"])),
        ["tests widened: added `**/test_*.rs`"]
    );
    assert_eq!(
        knobs(
            &base,
            &tested(&["**/tests_*.rs", "**/test_*.rs", "**/*_tests/**"])
        ),
        [
            "tests widened: added `**/test_*.rs`",
            "tests widened: added `**/*_tests/**`"
        ]
    );
    assert_eq!(
        knobs(&Rule::new("r", size()), &tested(&["**/a.rs", "**/b.rs"])),
        [
            "tests widened: added `**/a.rs`",
            "tests widened: added `**/b.rs`"
        ]
    );
    // Одно из двух добавленных повторяет прежний: повтор шире не делает.
    assert_eq!(
        knobs(&base, &tested(&["**/tests_*.rs", "**/x.rs", "**/x.rs"])),
        ["tests widened: added `**/x.rs`"]
    );
}

/// Переписанный шаблон — снятый и добавленный вместе: области не сравнить, мягче консервативно, и
/// ручка одна, `tests changed`.
#[test]
fn a_rewritten_glob_is_one_changed_knob() {
    assert_eq!(
        knobs(
            &tested(&["**/tests_*.rs", "**/old/**"]),
            &tested(&["**/tests_*.rs", "**/new/**", "**/newer/**"])
        ),
        ["tests changed: removed `**/old/**`, added `**/new/**`, added `**/newer/**`"]
    );
    assert_eq!(
        knobs(&tested(&["**/a.rs"]), &tested(&["**/b.rs"])),
        ["tests changed: removed `**/a.rs`, added `**/b.rs`"]
    );
}

/// Меньше тестовых файлов — строже и ничего не стоит: снятый шаблон, поле, убранное целиком, тот же
/// набор в другом порядке.
#[test]
fn a_removed_glob_or_an_emptied_field_is_free() {
    let two = tested(&["**/tests_*.rs", "**/test_*.rs"]);
    assert!(knobs(&two, &tested(&["**/tests_*.rs"])).is_empty());
    assert!(knobs(&two, &Rule::new("r", size())).is_empty());
    assert!(knobs(&two, &tested(&["**/test_*.rs", "**/tests_*.rs"])).is_empty());
    assert!(knobs(&two, &two).is_empty());
    assert!(knobs(&Rule::new("r", size()), &Rule::new("r", size())).is_empty());
}

/// Ручки тестовых путей идут после ручек меры, членов и области, и каждая ослабленная часть названа.
#[test]
fn every_loosened_part_of_the_rule_is_named_once() {
    let from = Rule::new("r", size())
        .with_members(&["core", "io"])
        .with_tests(&["**/a.rs"]);
    let to = Rule::new(
        "r",
        MeasureBuf::parse("file-lines", "limit=900,test_limit=1000").expect("valid"),
    )
    .with_members(&["core"])
    .with_tests(&["**/a.rs", "**/b.rs"]);
    assert_eq!(
        knobs(&from, &to),
        [
            "limit raised: limit 500 -> 900",
            "members narrowed: removed `io`",
            "tests widened: added `**/b.rs`",
        ]
    );
}
