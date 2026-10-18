//! Тесты меры `BannedEdges`: параметры, их отказы по имени и что в изменении меры ослабляет
//! правило (решение 68).

use crate::MeasureBuf;

fn edge(from: &str, to: &str, kinds: &str, reason: &str) -> Result<MeasureBuf, String> {
    MeasureBuf::parse(
        "banned-edges",
        &format!("from={from},to={to},kinds={kinds},reason={reason}"),
    )
}

fn ok(from: &str, to: &str, kinds: &str) -> MeasureBuf {
    edge(from, to, kinds, "the core stays below the tool").unwrap_or_else(|e| panic!("{e}"))
}

fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

#[test]
fn the_measure_has_four_parameters_and_no_scope() {
    let measure = ok("dacc-core", "dacc-cli", "normal;build");
    assert_eq!(measure.kind(), "banned-edges");
    assert_eq!(
        measure.params(),
        "from=dacc-core,to=dacc-cli,kinds=normal;build,reason=the core stays below the tool"
    );
    assert_eq!(measure.scope(), None);
    assert!(measure.is_graph());
    assert_eq!(
        MeasureBuf::parse("banned-edges", &measure.params()),
        Ok(measure)
    );
}

/// Виды не заданы — запрещено ребро любого вида; задан один или несколько — только они.
#[test]
fn kinds_are_empty_for_every_kind_or_a_list_of_known_kinds() {
    for kinds in ["", "dev", "normal;build", "normal;build;dev", "dev;normal"] {
        assert!(edge("a", "b", kinds, "why").is_ok(), "{kinds}");
    }
    for (kinds, needle) in [
        ("peer", "unknown dependency kind `peer`"),
        ("Normal", "unknown dependency kind `Normal`"),
        ("dev;dev", "kind `dev` is listed twice"),
        ("normal;build;normal", "kind `normal` is listed twice"),
    ] {
        let error = edge("a", "b", kinds, "why").unwrap_err();
        assert!(error.contains("parameter `kinds`"), "{kinds}: {error}");
        assert!(error.contains(needle), "{kinds}: {error}");
    }
}

/// Член называется именем пакета; ребро члена в самого себя не бывает.
#[test]
fn the_members_are_package_names_and_differ() {
    for (from, to, parameter) in [
        ("", "b", "from"),
        ("a", "", "to"),
        ("a b", "b", "from"),
        ("a", "b/c", "to"),
        ("a:dev", "b", "from"),
        ("9a", "b", "from"),
        ("a", "a", "to"),
    ] {
        let error = edge(from, to, "", "why").unwrap_err();
        assert!(
            error.contains(&format!("parameter `{parameter}`")),
            "{from}->{to}: {error}"
        );
    }
}

/// Причина непуста: правило без причины не объясняет, чего оно просит, и тот, кто ослабит его,
/// не знает, что снимает.
#[test]
fn the_reason_is_not_empty() {
    for reason in ["", " ", "   ", "\\t", "\\n", " \\t\\n "] {
        let error = edge("a", "b", "", reason).unwrap_err();
        assert!(error.contains("parameter `reason`"), "{reason:?}: {error}");
        assert!(error.contains("empty"), "{reason:?}: {error}");
    }
    assert!(edge("a", "b", "", "x").is_ok());
}

#[test]
fn malformed_parameters_are_refused() {
    for params in [
        "",
        "from=a,to=b,kinds=",
        "from=a,to=b,reason=why",
        "from=a,kinds=,reason=why",
        "from=a,to=b,kinds=,reason=why,scope=src/**",
        "from=a,to=b,kinds=,reason=why,from=c",
    ] {
        assert!(
            MeasureBuf::parse("banned-edges", params).is_err(),
            "{params}"
        );
    }
    // Запятая и точка с запятой внутри причины экранируются, как в любом тексте.
    assert!(
        edge("a", "b", "", "no, never; ever").is_err(),
        "unescaped comma"
    );
    let escaped = MeasureBuf::parse(
        "banned-edges",
        "from=a,to=b,kinds=,reason=no\\, never\\; ever",
    );
    assert!(escaped.is_ok(), "{escaped:?}");
}

/// Ребро другое — старое разрешено: ручка называет оба. Что изменилось в видах, при другом ребре
/// не сравнивается.
#[test]
fn a_different_edge_allows_the_old_one() {
    let old = ok("dacc-core", "dacc-cli", "");
    assert_eq!(
        knobs(&old, &ok("dacc-scan", "dacc-cli", "")),
        ["edge changed: `dacc-core -> dacc-cli` -> `dacc-scan -> dacc-cli`"]
    );
    assert_eq!(
        knobs(&old, &ok("dacc-core", "dacc-work", "dev")),
        ["edge changed: `dacc-core -> dacc-cli` -> `dacc-core -> dacc-work`"]
    );
}

/// Меньше запрещённых видов — мягче, и ручка называет, что запрещали и что запрещают теперь;
/// пустой список — все виды.
#[test]
fn narrowing_the_kinds_is_a_loosening_and_widening_is_not() {
    let all = ok("a", "b", "");
    assert_eq!(
        knobs(&all, &ok("a", "b", "normal;build")),
        ["kinds narrowed: `normal, build, dev` -> `normal, build`"]
    );
    assert_eq!(
        knobs(&all, &ok("a", "b", "dev")),
        ["kinds narrowed: `normal, build, dev` -> `dev`"]
    );
    assert_eq!(
        knobs(&ok("a", "b", "normal;build"), &ok("a", "b", "build")),
        ["kinds narrowed: `normal, build` -> `build`"]
    );
    // Заменить вид другим — старый разрешён.
    assert_eq!(
        knobs(&ok("a", "b", "normal"), &ok("a", "b", "dev")),
        ["kinds narrowed: `normal` -> `dev`"]
    );
    // Больше видов, весь набор явно и пустой список — строже или то же самое.
    assert!(knobs(&ok("a", "b", "dev"), &ok("a", "b", "")).is_empty());
    assert!(knobs(&ok("a", "b", "normal"), &ok("a", "b", "normal;dev")).is_empty());
    assert!(knobs(&all, &ok("a", "b", "normal;build;dev")).is_empty());
    assert!(knobs(&ok("a", "b", "normal;build;dev"), &all).is_empty());
    // Порядок записи видов — не смысл.
    assert!(knobs(&ok("a", "b", "dev;normal"), &ok("a", "b", "normal;dev")).is_empty());
}

/// Причина — пояснение, а не условие: её правка ничего не разрешает.
#[test]
fn rewording_the_reason_loosens_nothing() {
    let old = edge("a", "b", "", "old words").unwrap();
    let new = edge("a", "b", "", "new words").unwrap();
    assert!(knobs(&old, &new).is_empty());
}

#[test]
fn a_banned_edge_and_another_measure_are_different_measures() {
    let edge = ok("a", "b", "");
    let other = MeasureBuf::parse("lints-inherited", "").unwrap();
    assert_eq!(
        knobs(&edge, &other),
        ["measure changed: banned-edges -> lints-inherited"]
    );
    assert_eq!(
        knobs(&other, &edge),
        ["measure changed: lints-inherited -> banned-edges"]
    );
}
