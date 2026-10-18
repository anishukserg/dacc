//! Модульные тесты: меры, форматы проекций, тестовые файлы и основы лексера. Края лексера и
//! храповик крейта — в `tests/`.

use crate::scan::analyze;
use crate::{
    is_test_file, parse_allow, parse_rules, production_lines, render_allow, render_rules,
    AllowEntry, Measure, MeasureBuf, MeasureSchema, Rule, PROJECTION_HEADER,
};

const ALL: [Measure; 10] = [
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
            "lints-inherited"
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
    assert_eq!(
        ALL[8].params(),
        "pattern=unsafe {,scope=src/**,production_only=true,mode=exact"
    );
    assert_eq!(ALL[9].params(), "");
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
    ]
    .iter()
    .zip(ALL)
    .map(|(id, measure)| Rule {
        id: (*id).to_owned(),
        measure: buf(measure),
    })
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
    assert!(text.ends_with("r-lints\tlints-inherited\n"));
    assert_eq!(parse_rules(&text), Ok(rules));
    assert_eq!(parse_rules(&render_rules(&[])), Ok(Vec::new()));
}

/// Шаблон с табуляцией, переводом строки и запятой остаётся одной строкой TSV и читается
/// обратно тем же.
#[test]
fn an_escaped_pattern_keeps_the_projection_one_line_per_rule() {
    let rules = vec![Rule {
        id: "r-odd".to_owned(),
        measure: MeasureBuf::ForbiddenPattern {
            pattern: "Foo<A,\tB>\n::new".to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    }];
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

// --- проекция dacc.allow ---

fn entry(rule: &str, path: &str, measure: usize, discharge: &str) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: discharge.to_owned(),
    }
}

#[test]
fn allow_renders_the_spec_example_and_round_trips() {
    let entries = vec![
        entry("r-file-size", "src/gate.rs", 1148, "w-split-gate"),
        entry("r-file-size", "src/legacy.rs", 2300, "debt:TD-2026-0859"),
    ];
    let text = render_allow(&entries);
    assert_eq!(
        text,
        format!(
            "{PROJECTION_HEADER}\nr-file-size\tsrc/gate.rs\t1148\tw-split-gate\n\
             r-file-size\tsrc/legacy.rs\t2300\tdebt:TD-2026-0859\n"
        )
    );
    assert_eq!(parse_allow(&text), Ok(entries));
    assert_eq!(parse_allow(&render_allow(&[])), Ok(Vec::new()));
}

#[test]
fn allow_rejects_bad_lines() {
    for (text, needle) in [
        ("r-a\tsrc/a.rs\t1\n", "expected 4"),
        ("r-a\tsrc/a.rs\t1\tw-x\textra\n", "expected 4"),
        ("r-a\tsrc/a.rs\tmany\tw-x\n", "canonical number"),
        ("r-a\tsrc/a.rs\t007\tw-x\n", "canonical number"),
        ("r-a\tsrc/a.rs\t-1\tw-x\n", "canonical number"),
        ("r-a\t\t1\tw-x\n", "invalid path"),
        ("r-a\t/abs.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/../a.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc\\a.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/a b.rs\t1\tw-x\n", "invalid path"),
        ("r-a\tsrc/a.rs\t1\t\n", "invalid discharge"),
        ("r-a\tsrc/a.rs\t1\tw x\n", "invalid discharge"),
        ("\tsrc/a.rs\t1\tw-x\n", "invalid rule id"),
    ] {
        let err = parse_allow(text).expect_err(text);
        assert!(err.contains(needle), "{text:?}: {err}");
    }
}

// --- is_test_file ---

#[test]
fn test_files_by_path() {
    for path in [
        "tests/a.rs",
        "tests/common/mod.rs",
        "src/tests/x.rs",
        "src/tests.rs",
        "src/work_new_tests.rs",
        "src\\tests\\a.rs",
    ] {
        assert!(is_test_file(path, "fn a() {}"), "{path}");
    }
    for path in [
        "src/lib.rs",
        "src/contests.rs",
        "src/latests.rs",
        "src/testsuite/a.rs",
    ] {
        assert!(!is_test_file(path, "fn a() {}"), "{path}");
    }
}

#[test]
fn test_files_by_inner_cfg_test() {
    assert!(is_test_file("src/helpers.rs", "#![cfg(test)]\nfn a() {}\n"));
    assert!(is_test_file(
        "src/helpers.rs",
        "// c\n#![allow(x)]\n#![cfg(test)]\n"
    ));
    assert!(!is_test_file("src/helpers.rs", "#![cfg(not(test))]\n"));
    assert!(!is_test_file(
        "src/helpers.rs",
        "#![cfg(any(test, unix))]\n"
    ));
    assert!(!is_test_file(
        "src/helpers.rs",
        "fn a() { }\n// #![cfg(test)]\n"
    ));
    // Неразбираемый текст тестовым не считается.
    assert!(!is_test_file("src/helpers.rs", "#![cfg(test)]\n\"open"));
}

// --- лексер: основы ---

#[test]
fn plain_file_counts_all_physical_lines() {
    let text = "fn a() {}\n\nfn b() {}\n";
    assert_eq!(production_lines(text), Ok(text.lines().count()));
    assert_eq!(production_lines(""), Ok(0));
    assert_eq!(production_lines("fn a() {}"), Ok(1));
}

#[test]
fn inline_test_module_is_excluded_and_counted() {
    let text = "fn a() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\nfn b() {}\n";
    assert_eq!(production_lines(text), Ok(2));
    let a = analyze(text).unwrap();
    assert_eq!((a.total, a.production, a.inline_test_mods), (7, 2, 1));
}

#[test]
fn out_of_line_test_module_is_not_inline() {
    let text = "#[cfg(test)]\nmod tests;\nfn a() {}\n";
    let a = analyze(text).unwrap();
    assert_eq!((a.production, a.inline_test_mods), (1, 0));
}

#[test]
fn unterminated_input_is_an_error() {
    for text in [
        "fn a() { \"open",
        "/* open",
        "r#\"open\"",
        "fn a() {",
        "}",
        "fn a(]",
    ] {
        assert!(production_lines(text).is_err(), "{text:?}");
    }
}

#[test]
fn pub_mods_are_counted_at_top_level_only() {
    let text = "pub mod a;\npub(crate) mod b;\nmod c;\npub mod d {\n    pub mod e;\n}\n\
                #[cfg(test)]\npub mod f;\n";
    assert_eq!(analyze(text).unwrap().pub_mods, 2);
}
