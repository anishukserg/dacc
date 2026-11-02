//! Охват правила (работа w-rule-scope, ADR-2026-068): члены и область, которые лежат в правиле, а
//! не в мере; проекция `dacc.rules` с ними и без них; проверка охвата; мера `FileBytes`; ручки
//! ослабления охвата.

use crate::{
    parse_rules, render_rules, Loosening, Measure, MeasureBuf, MeasureSchema, Rule,
    PROJECTION_HEADER,
};

fn text(body: &str) -> String {
    format!("{PROJECTION_HEADER}\n{body}")
}

fn size() -> MeasureBuf {
    MeasureBuf::parse("file-lines", "limit=500,test_limit=1000").expect("a valid measure")
}

fn bytes(limit: usize) -> MeasureBuf {
    MeasureBuf::parse("file-bytes", &format!("limit={limit}")).expect("a valid measure")
}

fn forbidden() -> MeasureBuf {
    MeasureBuf::parse(
        "forbidden-pattern",
        "pattern=Rc,scope=src/**,production_only=true",
    )
    .expect("a valid measure")
}

// --- проекция ---

/// Прежняя проекция читается и пишется побайтно как раньше: охвата в ней нет, и ничего не
/// добавляется.
#[test]
fn a_projection_without_reach_is_read_and_written_byte_for_byte_as_before() {
    let old = text(
        "r-file-size\tfile-lines\tlimit=500,test_limit=500\n\
         r-no-part-files\tno-part-files\n\
         r-pub\tpub-mod-count\tmax=22\n\
         r-env\tforbidden-pattern\tpattern=std::env::var,scope=src/**;!src/gen/**,production_only=true\n\
         r-marker\tmarker-near\tpattern=unsafe {,marker=SAFETY:,window=2,scope=src/**,production_only=true\n\
         r-attr\trequired-attr\tattr=#![forbid(unsafe_code)]\n\
         r-inv\tpattern-inventory\tpattern=unsafe {,scope=src/**,production_only=true,mode=exact\n",
    );
    let rules = parse_rules(&old).expect("an old projection parses");
    assert!(rules
        .iter()
        .all(|rule| rule.members.is_empty() && rule.scope.is_empty()));
    assert_eq!(render_rules(&rules), old);
}

#[test]
fn members_and_scope_follow_the_measure_parameters_in_a_fixed_order() {
    let line = "r-size\tfile-lines\tlimit=500,test_limit=1000,members=core;query-engine,scope=src/query/**;!src/query/gen/**\n";
    let rules = parse_rules(&text(line)).expect("a projection with reach parses");
    assert_eq!(rules[0].measure, size());
    assert_eq!(rules[0].members, ["core", "query-engine"]);
    assert_eq!(rules[0].scope, ["src/query/**", "!src/query/gen/**"]);
    assert_eq!(render_rules(&rules), text(line));

    // В тексте порядок любой, при выводе — порядок схемы, затем члены, затем область.
    let shuffled = text("r-size\tfile-lines\tscope=src/x/**,members=a,test_limit=1,limit=2\n");
    assert_eq!(
        render_rules(&parse_rules(&shuffled).expect("parses")),
        text("r-size\tfile-lines\tlimit=2,test_limit=1,members=a,scope=src/x/**\n")
    );
    // Мера без параметров: охват — единственное, что стоит в колонке параметров.
    let bare = text("r-mod\tno-mod-rs\tmembers=core\nr-part\tno-part-files\tscope=src/**\n");
    let rules = parse_rules(&bare).expect("parses");
    assert_eq!(rules[0].measure, MeasureBuf::NoModRs);
    assert_eq!(rules[1].scope, ["src/**"]);
    assert_eq!(render_rules(&rules), bare);
}

/// Члены допустимы у мер, что судят крейт, область — у мер файлов; прочее закрыто отказом, а не
/// молчаливо принято.
#[test]
fn reach_the_measure_cannot_take_is_refused_when_the_projection_is_read() {
    let size = "r\tfile-lines\tlimit=1,test_limit=1";
    for (line, needle) in [
        (format!("{size},members=\n"), "parameter `members`"),
        (
            format!("{size},members=a,members=b\n"),
            "duplicate parameter `members`",
        ),
        (format!("{size},members=a;a\n"), "twice"),
        (format!("{size},members=a b\n"), "member name"),
        (format!("{size},members=a;;b\n"), "empty element"),
        (format!("{size},scope=\n"), "parameter `scope`"),
        (format!("{size},scope=!src/**\n"), "no include glob"),
        (
            format!("{size},scope=src/a/**,scope=src/b/**\n"),
            "duplicate parameter `scope`",
        ),
        (
            "r\tpub-mod-count\tmax=3,scope=src/**\n".to_owned(),
            "crate root",
        ),
        (
            "r\trequired-attr\tattr=#![forbid(unsafe_code)],scope=src/**\n".to_owned(),
            "crate root",
        ),
    ] {
        let error = parse_rules(&text(&line)).expect_err(&line);
        assert!(error.contains(needle), "{line}: {error}");
        assert!(error.starts_with("line 2:"), "{line}: {error}");
    }
}

/// Область у меры с собственной областью — её параметр, а не охват правила: дубликат — отказ меры.
#[test]
fn a_measure_with_its_own_scope_keeps_it_as_a_measure_parameter() {
    let line =
        "r-env\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true,members=core\n";
    let rules = parse_rules(&text(line)).expect("parses");
    assert_eq!(rules[0].measure, forbidden());
    assert!(rules[0].scope.is_empty());
    assert_eq!(rules[0].members, ["core"]);
    assert_eq!(render_rules(&rules), text(line));
}

// --- проверка охвата ---

#[test]
fn a_hand_built_rule_is_validated_like_a_projection_line() {
    assert!(Rule::new("r", size()).validate().is_ok());
    assert!(Rule::new("r", size())
        .with_members(&["core"])
        .with_scope(&["src/**", "!src/gen/**"])
        .validate()
        .is_ok());
    for (rule, needle) in [
        (
            Rule::new("r", forbidden()).with_scope(&["src/**"]),
            "own `scope`",
        ),
        (
            Rule::new("r", MeasureBuf::PubModCount { max: 3 }).with_scope(&["src/**"]),
            "crate root",
        ),
        (Rule::new("r", size()).with_members(&["a", "a"]), "twice"),
        (Rule::new("r", size()).with_members(&["a/b"]), "member name"),
        (
            Rule::new("r", size()).with_scope(&["!src/**"]),
            "no include glob",
        ),
    ] {
        let error = rule.validate().expect_err(needle);
        assert!(error.contains(needle), "{needle}: {error}");
    }
    // Мера графа судится по снимку, а не крейтом: ни членов, ни области.
    for rule in [
        Rule::new("r", MeasureBuf::LintsInherited).with_members(&["core"]),
        Rule::new("r", MeasureBuf::LintsInherited).with_scope(&["src/**"]),
    ] {
        let error = rule.validate().expect_err("a graph measure takes no reach");
        assert!(error.contains("not judged per crate"), "{error}");
    }
    // Члены у мер крейта законны, у мер вне крейта — нет: проверяет сама мера.
    assert!(Rule::new("r", MeasureBuf::PubModCount { max: 3 })
        .with_members(&["core"])
        .validate()
        .is_ok());
}

#[test]
fn the_scope_a_rule_reports_is_its_own_or_the_measures() {
    assert_eq!(Rule::new("r", size()).scope_globs(), None);
    assert_eq!(
        Rule::new("r", size()).with_scope(&["src/**"]).scope_globs(),
        Some(vec!["src/**"])
    );
    assert_eq!(
        Rule::new("r", forbidden()).scope_globs(),
        Some(vec!["src/**"])
    );
}

// --- FileBytes ---

#[test]
fn the_byte_measure_is_a_plain_limit_with_its_own_projection_name() {
    let measure = Measure::FileBytes { limit: 40_000 };
    assert_eq!(measure.kind(), "file-bytes");
    assert_eq!(measure.params(), "limit=40000");
    assert_eq!(measure.to_buf(), Ok(bytes(40_000)));
    assert_eq!(measure.scope(), None);
    let schema = MeasureSchema::by_kind("file-bytes").expect("a schema row");
    assert_eq!(schema.variant, "FileBytes");
    assert_eq!(
        parse_rules(&text("r-bytes\tfile-bytes\tlimit=40000,scope=src/**\n")).expect("parses")[0]
            .scope,
        ["src/**"]
    );
    assert!(MeasureBuf::parse("file-bytes", "limit=040").is_err());
    assert!(MeasureBuf::parse("file-bytes", "").is_err());
}

// --- NoNumberedParts: разрешённый каталог — исключение области ---

/// Мера без параметров берёт область, и разрешённый каталог пишется исключением в ней; у меры нет
/// ключа для перечня каталогов, и лишний параметр — отказ.
#[test]
fn the_numbered_parts_measure_takes_the_allowed_directories_as_scope_exclusions() {
    let line = "r-numbered\tno-numbered-parts\tscope=**;!**/*_mutation_hardening_tests/**\n";
    let rules = parse_rules(&text(line)).expect("parses");
    assert_eq!(rules[0].measure, MeasureBuf::NoNumberedParts);
    assert_eq!(rules[0].scope, ["**", "!**/*_mutation_hardening_tests/**"]);
    assert_eq!(render_rules(&rules), text(line));
    for line in [
        "r\tno-numbered-parts\tdirs=a\n",
        "r\tno-numbered-parts\tallowed=a;b\n",
    ] {
        let error = parse_rules(&text(line)).expect_err(line);
        assert!(error.contains("unexpected parameters"), "{line}: {error}");
    }
    let error = parse_rules(&text("r\tno-numbered-parts\tscope=!src/**\n")).expect_err("scope");
    assert!(error.contains("no include glob"), "{error}");
}

// --- ручки ---

fn knobs(old: &Rule, new: &Rule) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|Loosening { knob, detail }| format!("{knob}: {detail}"))
        .collect()
}

/// Охват — там, где правило действует: меньше членов мягче. Убранное имя и переход от всех членов к
/// списку — ручка `members narrowed`; больше членов и пустой список строже и ничего не стоят.
#[test]
fn fewer_members_loosen_and_more_members_or_all_members_do_not() {
    let one = Rule::new("r", size()).with_members(&["core"]);
    let two = Rule::new("r", size()).with_members(&["core", "query"]);
    let all = Rule::new("r", size());
    assert_eq!(knobs(&two, &one), ["members narrowed: removed `query`"]);
    assert_eq!(
        knobs(&all, &two),
        ["members narrowed: every member -> `core`, `query`"]
    );
    assert_eq!(
        knobs(
            &Rule::new("r", size()).with_members(&["core", "query", "util"]),
            &Rule::new("r", size()).with_members(&["util"])
        ),
        [
            "members narrowed: removed `core`",
            "members narrowed: removed `query`"
        ]
    );
    // Члены сравниваются по тексту, как область: из одних имён в другие — переписанный список,
    // снятое и добавленное вместе несравнимы (ADR-2026-070, решение 5), ручка `members changed`.
    assert_eq!(
        knobs(
            &one,
            &Rule::new("r", size()).with_members(&["query", "util"])
        ),
        ["members changed: removed `core`, added `query`, added `util`"]
    );
    assert!(knobs(&one, &two).is_empty());
    assert!(knobs(&one, &all).is_empty());
    assert!(knobs(&all, &all).is_empty());
    // Порядок членов смысла не меняет.
    assert!(knobs(
        &two,
        &Rule::new("r", size()).with_members(&["query", "core"])
    )
    .is_empty());
}

/// Область охвата сужает снятый включающий шаблон, добавленное исключение и переход от пустой
/// области (все файлы) к заданной; шире и пустая область вместо заданной ничего не стоят;
/// переписанный шаблон несравним и мягче.
#[test]
fn a_narrower_scope_loosens_and_the_empty_scope_means_every_file() {
    let base =
        Rule::new("r", size()).with_scope(&["src/query/**", "src/io/**", "!src/query/gen/**"]);
    let all = Rule::new("r", size());
    let scoped = |globs: &[&str]| Rule::new("r", size()).with_scope(globs);
    assert_eq!(
        knobs(&base, &scoped(&["src/query/**", "!src/query/gen/**"])),
        ["scope narrowed: removed `src/io/**`"]
    );
    assert_eq!(
        knobs(
            &base,
            &scoped(&[
                "src/query/**",
                "src/io/**",
                "!src/query/gen/**",
                "!src/io/old/**"
            ])
        ),
        ["scope narrowed: added the exclusion `src/io/old/**`"]
    );
    assert_eq!(
        knobs(&all, &base),
        ["scope narrowed: every file -> `src/query/**`, `src/io/**`, `!src/query/gen/**`"]
    );
    assert_eq!(
        knobs(
            &base,
            &scoped(&["src/query/exec/**", "src/io/**", "!src/query/gen/**"])
        ),
        ["scope changed: removed `src/query/**`, added `src/query/exec/**`"]
    );
    // Шире — добавить шаблон, сохранив прежние, снять исключение, убрать область — бесплатно.
    assert!(knobs(
        &scoped(&["src/query/**"]),
        &scoped(&["src/query/**", "src/other/**"])
    )
    .is_empty());
    assert!(knobs(&base, &scoped(&["src/query/**", "src/io/**"])).is_empty());
    assert!(knobs(&base, &all).is_empty());
    assert!(knobs(&all, &all).is_empty());
}

#[test]
fn a_raised_byte_limit_loosens_and_every_loosened_part_is_named_once() {
    let old = Rule::new("r", bytes(20_000)).with_scope(&["src/**"]);
    assert_eq!(
        knobs(&old, &Rule::new("r", bytes(30_000)).with_scope(&["src/**"])),
        ["limit raised: limit 20000 -> 30000"]
    );
    assert!(knobs(&old, &Rule::new("r", bytes(10_000)).with_scope(&["src/**"])).is_empty());

    let from = Rule::new("r", size())
        .with_members(&["core", "io"])
        .with_scope(&["src/query/**", "src/io/**"]);
    let to = Rule::new(
        "r",
        MeasureBuf::parse("file-lines", "limit=900,test_limit=1000").expect("valid"),
    )
    .with_members(&["core"])
    .with_scope(&["src/query/**"]);
    assert_eq!(
        knobs(&from, &to),
        [
            "limit raised: limit 500 -> 900",
            "members narrowed: removed `io`",
            "scope narrowed: removed `src/io/**`",
        ]
    );
}

/// Смена меры (строки на байты) — одна ручка вида меры; охват при этом сравнивается как обычно.
#[test]
fn a_change_of_measure_is_one_knob_and_the_reach_is_still_compared() {
    let lines = Rule::new("r", size()).with_members(&["core", "io"]);
    let to_bytes = Rule::new("r", bytes(500)).with_members(&["core"]);
    assert_eq!(
        knobs(&lines, &to_bytes),
        [
            "measure changed: file-lines -> file-bytes",
            "members narrowed: removed `io`"
        ]
    );
}

/// Новое разрешение — новое исключение области, и это ручка `scope narrowed`, как у любой меры
/// файла; смена с `NoPartFiles` на `NoNumberedParts` — смена меры.
#[test]
fn adding_an_allowed_directory_to_the_numbered_parts_rule_loosens_it() {
    let numbered = |globs: &[&str]| Rule::new("r", MeasureBuf::NoNumberedParts).with_scope(globs);
    let base = numbered(&["**", "!**/*_mutation_hardening_tests/**"]);
    assert_eq!(
        knobs(
            &base,
            &numbered(&["**", "!**/*_mutation_hardening_tests/**", "!src/legacy/**"])
        ),
        ["scope narrowed: added the exclusion `src/legacy/**`"]
    );
    assert_eq!(
        knobs(&Rule::new("r", MeasureBuf::NoNumberedParts), &base),
        ["scope narrowed: every file -> `**`, `!**/*_mutation_hardening_tests/**`"]
    );
    assert!(knobs(&base, &numbered(&["**"])).is_empty());
    assert_eq!(
        knobs(
            &Rule::new("r", MeasureBuf::NoPartFiles),
            &Rule::new("r", MeasureBuf::NoNumberedParts)
        ),
        ["measure changed: no-part-files -> no-numbered-parts"]
    );
}
