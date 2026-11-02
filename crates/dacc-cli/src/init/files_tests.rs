use super::*;

fn input<'a>(author: &'a str, doc: &'a str) -> Inputs<'a> {
    Inputs {
        doc,
        author,
        date: (2026, 11, 3),
        head: "0123456789abcdef0123456789abcdef01234567",
        version: "1.1.0",
    }
}

/// Крейты слоёв, которых реестр на одном фасаде не называет.
const LAYERS: [&str; 8] = [
    "dacc_core",
    "dacc_work",
    "dacc_knowledge",
    "dacc_scan",
    "dacc_rules",
    "dacc_derive",
    "dacc_journal",
    "dacc_access",
];

/// Автор попадает в записи литералом Rust: кавычка и обратная косая черта экранируются, имя не
/// может ни закрыть строку, ни вписать код.
#[test]
fn the_author_is_written_as_an_escaped_literal() {
    let author = r#"Ann "the \ owner" <a@b>"#;
    let input = input(author, "doc");
    for text in [adr(&input), rfc(&input), admission(&input)] {
        assert!(text.contains(r#""Ann \"the \\ owner\" <a@b>""#), "{text}");
        assert!(!text.contains(author), "{text}");
    }
}

/// Номера и даты: решение и спецификация несут год сегодняшней даты; даты записей — сегодняшние.
#[test]
fn identifiers_and_dates_follow_today() {
    let input = input("Name", "doc");
    let ids = input.ids();
    assert_eq!(
        (ids.adr.as_str(), ids.rfc.as_str()),
        ("adr-2026-001", "rfc-2026-001")
    );
    assert!(adr(&input).contains("decided_at: dacc::date!(2026, 11, 3),"));
    assert!(adr(&input).contains("related_rfcs: &[crate::rfc::rfc_2026_001],"));
    assert!(rfc(&input).contains("decided_by: &[crate::adr::adr_2026_001],"));
    assert!(work(&input).contains("WorkOrigin::Decision(crate::adr::adr_2026_001)"));
}

/// Записи пишутся через фасад: ни одного крейта слоёв, ни одного `dacc_`.
#[test]
fn records_name_the_facade_and_no_layer_crate() {
    let input = input("Name", "doc");
    for text in [
        adr(&input),
        rfc(&input),
        thrust(),
        slice(&input),
        work(&input),
        admission(&input),
        taxonomy_rs(),
        build_rs(),
        lib_rs(),
    ] {
        for layer in LAYERS {
            assert!(!text.contains(layer), "{layer}: {text}");
            assert!(!text.contains(&layer.replace('_', "-")), "{layer}: {text}");
        }
    }
    let manifest = cargo_toml(&input);
    assert!(
        manifest.contains("[dependencies]\ndacc = \"=1.1.0\"\n"),
        "{manifest}"
    );
    assert!(
        manifest.contains("[build-dependencies]\ndacc = \"=1.1.0\"\n"),
        "{manifest}"
    );
    for layer in LAYERS {
        assert!(!manifest.contains(&layer.replace('_', "-")), "{manifest}");
    }
}

/// `lib.rs` — одна строка `include!`, как у образца фасада.
#[test]
fn lib_rs_is_one_include_line() {
    let text = lib_rs();
    let includes: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("include!"))
        .collect();
    assert_eq!(
        includes,
        ["include!(concat!(env!(\"OUT_DIR\"), \"/dacc-registry.rs\"));"]
    );
    // Вызова `check_crate!` нет: он требует `dacc.rules`, снимок рабочего пространства и запись
    // компонента на каждого члена (ADR-2026-075); вызов добавляется вместе с первым правилом.
    assert!(!text.contains("check_crate"), "{text}");
}

/// `dacc.toml` читается инструментом: каталог реестра, пол 0 и граница — ключи плоского TOML.
#[test]
fn dacc_toml_is_read_by_the_tool() {
    let dir = std::env::temp_dir().join(format!("dacc-init-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("dacc.toml"),
        dacc_toml(&input("Name", "tools/registry")),
    )
    .unwrap();
    let config = crate::config::Config::read_dir(&dir).expect("dacc.toml разобран");
    assert_eq!(config.doc, "tools/registry");
    assert_eq!(config.doctest_floor, 0);
    assert!(config.doctest_floor_exact);
    assert_eq!(
        config.admission_approved_through.as_deref(),
        Some("0123456789abcdef0123456789abcdef01234567")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Версия фасада точная в обоих разделах: ни `^`, ни голая версия. С `^` `cargo update` поднял бы
/// закрепление до новейшего 1.x, и инструмент, не самый новый, отказал бы `tool-version-drift`
/// сразу после `init`.
#[test]
fn the_facade_is_pinned_to_the_exact_version_of_the_tool() {
    let manifest = cargo_toml(&input("Name", "doc"));
    let pinned: Vec<&str> = manifest
        .lines()
        .filter(|line| line.starts_with("dacc = "))
        .collect();
    assert_eq!(
        pinned,
        ["dacc = \"=1.1.0\"", "dacc = \"=1.1.0\""],
        "{manifest}"
    );
    assert!(!manifest.contains("\"^"), "{manifest}");
    assert!(!manifest.contains("dacc = \"1."), "{manifest}");
}

/// Секции необязательных полей в черновиках пусты, и пустая секция не пишется: запись кончается
/// запятой, а не `;` перед закрывающей скобкой.
#[test]
fn drafts_have_no_empty_optional_section() {
    let input = input("Name", "doc");
    for text in [
        adr(&input),
        rfc(&input),
        thrust(),
        slice(&input),
        work(&input),
        admission(&input),
    ] {
        for line in text.lines().filter(|line| line.starts_with(' ')) {
            assert!(!line.trim_end().ends_with(';'), "{line}\n{text}");
            assert!(!line.trim_end().ends_with("};"), "{line}\n{text}");
        }
        assert!(!text.contains(";\n);"), "{text}");
    }
}
