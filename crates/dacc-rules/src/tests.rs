//! Модульные тесты: меры и форматы проекции `dacc.rules`. Проекция `dacc.allow`, тестовые файлы и
//! основы лексера — в `scan_tests.rs`; края лексера и храповик крейта — в `tests/`.

use crate::{
    parse_rules, render_rules, Measure, MeasureBuf, MeasureSchema, Rule, PROJECTION_HEADER,
};

const ALL: [Measure; 15] = [
    Measure::FileLines {
        limit: 500,
        test_limit: 1000,
    },
    Measure::NoModRs,
    Measure::NoPartFiles,
    Measure::TestLocality,
    Measure::PubModCount { max: 22 },
    Measure::ForbiddenPattern {
        pattern: "std::env::var",
        scope: &["src/**", "!src/gen/**"],
        production_only: true,
    },
    Measure::MarkerNear {
        pattern: "unsafe {",
        marker: "SAFETY:",
        window: 2,
        scope: &["src/**"],
        production_only: true,
    },
    Measure::RequiredAttr {
        attr: "#![forbid(unsafe_code)]",
    },
    Measure::PatternInventory {
        pattern: "unsafe {",
        scope: &["src/**"],
        production_only: true,
        mode: "exact",
    },
    Measure::LintsInherited,
    Measure::BannedEdges {
        from: "dacc-core",
        to: "dacc-cli",
        kinds: &["normal", "build"],
        reason: "the core stays below the tool, always",
    },
    Measure::Acyclic {
        kinds: &["normal", "build"],
    },
    Measure::BuildScripts {
        allowed: &["dacc-doc", "demo-doc"],
    },
    Measure::FileBytes { limit: 40_000 },
    Measure::NoNumberedParts,
];

/// Мера, прошедшая через проекцию: так её видят макрос и калитка.
fn buf(measure: Measure) -> MeasureBuf {
    measure.to_buf().expect("the sample measure is valid")
}

// --- Measure ---

#[test]
fn kinds_are_the_projection_names() {
    let kinds: Vec<&str> = ALL.iter().map(Measure::kind).collect();
    assert_eq!(
        kinds,
        [
            "file-lines",
            "no-mod-rs",
            "no-part-files",
            "test-locality",
            "pub-mod-count",
            "forbidden-pattern",
            "marker-near",
            "required-attr",
            "pattern-inventory",
            "lints-inherited",
            "banned-edges",
            "acyclic",
            "build-scripts",
            "file-bytes",
            "no-numbered-parts"
        ]
    );
}

#[test]
fn every_measure_round_trips_through_kind_and_params() {
    for m in ALL {
        let parsed = MeasureBuf::parse(m.kind(), &m.params());
        assert_eq!(parsed, m.to_buf(), "{m:?}");
        assert!(parsed.is_ok(), "{m:?}");
    }
    assert_eq!(ALL[0].params(), "limit=500,test_limit=1000");
    assert_eq!(ALL[4].params(), "max=22");
    assert_eq!(ALL[1].params(), "");
    assert_eq!(
        ALL[5].params(),
        "pattern=std::env::var,scope=src/**;!src/gen/**,production_only=true"
    );
    assert_eq!(
        ALL[6].params(),
        "pattern=unsafe {,marker=SAFETY:,window=2,scope=src/**,production_only=true"
    );
    assert_eq!(ALL[7].params(), "attr=#![forbid(unsafe_code)]");
    assert_eq!(ALL[13].params(), "limit=40000");
    assert_eq!(ALL[14].params(), "");
    assert_eq!(
        ALL[8].params(),
        "pattern=unsafe {,scope=src/**,production_only=true,mode=exact"
    );
    assert_eq!(ALL[9].params(), "");
    assert_eq!(
        ALL[10].params(),
        "from=dacc-core,to=dacc-cli,kinds=normal;build,reason=the core stays below the tool\\, always"
    );
    assert_eq!(ALL[11].params(), "kinds=normal;build");
    assert_eq!(ALL[12].params(), "allowed=dacc-doc;demo-doc");
}

/// Каждая мера описана схемой: имя, имя варианта и ключи с типами в том же порядке, в каком
/// мера их выводит.
#[test]
fn every_measure_agrees_with_its_schema() {
    for m in ALL {
        let schema = MeasureSchema::by_kind(m.kind()).expect("a schema row");
        assert_eq!(m.schema(), schema, "{m:?}");
        assert_eq!(schema.params.len(), m.to_values().len(), "{m:?}");
        assert_eq!(schema.render(&m.to_values()), m.params(), "{m:?}");
        let variant = format!("{m:?}");
        assert!(
            variant.starts_with(schema.variant),
            "{variant} vs {}",
            schema.variant
        );
    }
}

/// Область есть только у мер с областью: шаблоны как записаны, исключения с `!`.
#[test]
fn only_measures_with_a_scope_name_one() {
    assert_eq!(ALL[5].scope(), Some(vec!["src/**", "!src/gen/**"]));
    assert_eq!(buf(ALL[5]).scope(), Some(vec!["src/**", "!src/gen/**"]));
    assert_eq!(ALL[6].scope(), Some(vec!["src/**"]));
    assert_eq!(buf(ALL[6]).scope(), Some(vec!["src/**"]));
    assert_eq!(ALL[8].scope(), Some(vec!["src/**"]));
    assert_eq!(buf(ALL[8]).scope(), Some(vec!["src/**"]));
    for m in ALL[..5].iter().chain(&ALL[7..8]).chain(&ALL[9..]) {
        assert_eq!(m.scope(), None, "{m:?}");
        assert_eq!(buf(*m).scope(), None, "{m:?}");
    }
}

/// Мера с параметрами `Copy` и строится в `const`; разобранная мера владеет своими строками.
#[test]
fn the_registry_form_is_copy_and_the_parsed_form_owns_its_text() {
    fn copy<T: Copy>(_: T) {}
    copy(ALL[5]);
    copy(ALL[6]);
    const F: Measure = Measure::ForbiddenPattern {
        pattern: "Rc",
        scope: &["src/**"],
        production_only: false,
    };
    const K: &str = F.kind();
    assert_eq!(K, "forbidden-pattern");
    let owned = buf(F);
    assert_eq!(
        owned,
        MeasureBuf::ForbiddenPattern {
            pattern: "Rc".to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        }
    );
}

#[test]
fn measure_is_const_constructible() {
    const M: Measure = Measure::FileLines {
        limit: 1,
        test_limit: 2,
    };
    const K: &str = M.kind();
    assert_eq!(K, "file-lines");
}

#[test]
fn params_may_come_in_any_order() {
    assert_eq!(
        MeasureBuf::parse("file-lines", "test_limit=9,limit=3"),
        Ok(MeasureBuf::FileLines {
            limit: 3,
            test_limit: 9
        })
    );
    assert_eq!(
        MeasureBuf::parse(
            "forbidden-pattern",
            "production_only=false,scope=src/**,pattern=Rc"
        ),
        MeasureBuf::parse(
            "forbidden-pattern",
            "pattern=Rc,scope=src/**,production_only=false"
        )
    );
    assert_eq!(
        MeasureBuf::parse(
            "marker-near",
            "window=2,production_only=true,scope=src/**,marker=SAFETY:,pattern=unsafe {"
        ),
        MeasureBuf::parse("marker-near", &ALL[6].params())
    );
}

#[test]
fn malformed_measures_are_rejected() {
    for (kind, params) in [
        ("nope", ""),
        ("file-lines", ""),
        ("file-lines", "limit=5"),
        ("file-lines", "limit=5,limit=6"),
        ("file-lines", "limit=5,test_limit=x"),
        ("file-lines", "limit=5,test_limit=1,extra=2"),
        ("file-lines", "limit=05,test_limit=1"),
        ("file-lines", "limit=+5,test_limit=1"),
        ("file-lines", "limit=,test_limit=1"),
        ("pub-mod-count", "max"),
        ("pub-mod-count", "min=3"),
        ("pub-mod-count", "max=99999999999999999999999"),
        ("no-mod-rs", "max=1"),
        ("test-locality", "x"),
        ("no-numbered-parts", "x"),
        ("no-numbered-parts", "dirs=a"),
        ("forbidden-pattern", ""),
        ("forbidden-pattern", "pattern=Rc,scope=src/**"),
        (
            "forbidden-pattern",
            "pattern=Rc,scope=src/**,production_only=yes",
        ),
        (
            "forbidden-pattern",
            "pattern=Rc,scope=src/**,production_only=true,x=1",
        ),
    ] {
        assert!(MeasureBuf::parse(kind, params).is_err(), "{kind} {params}");
    }
}

/// Негодный шаблон или область отвергаются там же, где разбирается проекция, и ошибка называет
/// параметр.
#[test]
fn a_bad_pattern_or_scope_is_refused_by_name() {
    let with = |pattern: &str, scope: &str| {
        MeasureBuf::parse(
            "forbidden-pattern",
            &format!("pattern={pattern},scope={scope},production_only=true"),
        )
    };
    assert!(with("Rc", "src/**").is_ok());
    for (pattern, scope, reason) in [
        ("", "src/**", "parameter `pattern`"),
        ("\"open", "src/**", "parameter `pattern`"),
        ("42", "src/**", "parameter `pattern`"),
        ("Rc", "", "parameter `scope`"),
        ("Rc", "!src/**", "no include glob"),
        ("Rc", "src/a b", "parameter `scope`"),
        ("Rc", "src/**;/abs", "parameter `scope`"),
    ] {
        let err = with(pattern, scope).expect_err(&format!("{pattern} {scope}"));
        assert!(err.contains(reason), "{pattern} {scope}: {err}");
    }
}

// --- проекция dacc.rules ---

fn sample_rules() -> Vec<Rule> {
    [
        "r-file-size",
        "r-no-mod-rs",
        "r-no-part",
        "r-locality",
        "r-pub-mod",
        "r-env",
        "r-safety",
        "r-attr",
        "r-unsafe-inventory",
        "r-lints",
        "r-edge",
        "r-acyclic",
        "r-scripts",
    ]
    .iter()
    .zip(ALL)
    .map(|(id, measure)| Rule::new(*id, buf(measure)))
    .collect()
}

#[test]
fn rules_render_matches_the_spec_and_round_trips() {
    let rules = sample_rules();
    let text = render_rules(&rules);
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(PROJECTION_HEADER));
    assert_eq!(
        lines.next(),
        Some("r-file-size\tfile-lines\tlimit=500,test_limit=1000")
    );
    assert_eq!(lines.next(), Some("r-no-mod-rs\tno-mod-rs"));
    assert!(text.contains(
        "r-env\tforbidden-pattern\tpattern=std::env::var,scope=src/**;!src/gen/**,production_only=true\n"
    ));
    assert!(text.contains(
        "r-safety\tmarker-near\tpattern=unsafe {,marker=SAFETY:,window=2,scope=src/**,production_only=true\n"
    ));
    assert!(text.contains("r-attr\trequired-attr\tattr=#![forbid(unsafe_code)]\n"));
    assert!(text.contains(
        "r-unsafe-inventory\tpattern-inventory\tpattern=unsafe {,scope=src/**,production_only=true,mode=exact\n"
    ));
    assert!(text.contains("r-lints\tlints-inherited\n"));
    assert!(text.contains(
        "r-edge\tbanned-edges\tfrom=dacc-core,to=dacc-cli,kinds=normal;build,reason=the core stays below the tool\\, always\n"
    ));
    assert!(text.contains("r-acyclic\tacyclic\tkinds=normal;build\n"));
    assert!(text.ends_with("r-scripts\tbuild-scripts\tallowed=dacc-doc;demo-doc\n"));
    assert_eq!(parse_rules(&text), Ok(rules));
    assert_eq!(parse_rules(&render_rules(&[])), Ok(Vec::new()));
}

/// Шаблон с табуляцией, переводом строки и запятой остаётся одной строкой TSV и читается
/// обратно тем же.
#[test]
fn an_escaped_pattern_keeps_the_projection_one_line_per_rule() {
    let rules = vec![Rule::new(
        "r-odd",
        MeasureBuf::ForbiddenPattern {
            pattern: "Foo<A,\tB>\n::new".to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    )];
    let text = render_rules(&rules);
    assert_eq!(text.lines().count(), 2, "{text:?}");
    assert_eq!(text.lines().nth(1).map(|l| l.split('\t').count()), Some(3));
    assert!(text.contains("pattern=Foo<A\\,\\tB>\\n::new"), "{text:?}");
    assert_eq!(parse_rules(&text), Ok(rules));
}

/// Проекция, порождённая прежним инструментом, читается и выводится без единого байта различия:
/// формат расширен, а не сменён.
#[test]
fn a_projection_written_before_the_extension_round_trips_byte_for_byte() {
    let old = format!(
        "{PROJECTION_HEADER}\nr-file-size\tfile-lines\tlimit=500,test_limit=500\nr-no-part-files\tno-part-files\nr-pub\tpub-mod-count\tmax=22\n"
    );
    let rules = parse_rules(&old).expect("an old projection parses");
    assert_eq!(rules.len(), 3);
    assert_eq!(render_rules(&rules), old);
}

#[test]
fn rules_reject_bad_lines_with_the_line_number() {
    for (text, needle) in [
        ("# c\nr-a\n", "line 2"),
        ("r-a\tno-mod-rs\textra\tmore\n", "line 1"),
        ("r-a\tno-mod-rs\textra\n", "unexpected parameters"),
        ("r-a\tno-mod-rs\t\n", "empty parameter"),
        ("r a\tno-mod-rs\n", "invalid rule id"),
        ("\tno-mod-rs\n", "invalid rule id"),
        ("r-a\tbogus\n", "unknown measure"),
        ("r-a\tforbidden-pattern\n", "line 1"),
        ("r-a\tforbidden-pattern\tpattern=Rc\n", "missing parameter"),
        ("r-a\tmarker-near\n", "line 1"),
        ("r-a\tmarker-near\tpattern=Rc\n", "missing parameter"),
        ("r-a\tno-mod-rs\nr-a\tno-part-files\n", "duplicate rule"),
        ("r-a\tno-mod-rs\n\nr-b\tno-mod-rs\n", "line 2"),
        ("r-a\tfile-lines\tlimit=1\n", "missing parameter"),
    ] {
        let err = parse_rules(text).expect_err(text);
        assert!(err.contains(needle), "{text:?}: {err}");
    }
}
