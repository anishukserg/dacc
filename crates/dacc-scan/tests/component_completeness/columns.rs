//! Колонки записей `third_party!` (работа w-component-columns, ADR-2026-082): «в продукте»
//! скан вычисляет по снимку и сверяет с записью. `Yes` — пакет в `ext=` публикуемого члена с
//! видом normal, `Indirect` — только вид build у публикуемого, `No` — иначе. Отказ называет
//! вычисленное значение и член с видом, который его дал.

use super::{emit, refusal, registry_with, snapshot_publishing, third_party};

/// Реестр с одной записью пакета `package`, у которой «в продукте» — `written`.
fn with_one_record(tag: &str, snapshot: &str, package: &str, written: &str) -> std::path::PathBuf {
    let file = format!("tp-{package}.rs");
    registry_with(
        tag,
        snapshot,
        &[(
            &file,
            third_party(&format!("tp-{package}"), package, written),
        )],
    )
}

/// Верные значения проходят во всех трёх оценках: `Yes` — normal у публикуемого, `Indirect` — build
/// у публикуемого, `No` — dev у публикуемого и normal у непубликуемого.
#[test]
fn every_rating_of_in_product_passes_when_it_matches_the_snapshot() {
    let snapshot = snapshot_publishing(
        "chrono:normal:registry,serde:dev:registry,tokio:build:registry",
        "yes",
        "local:normal:path",
        "no",
    );
    let root = registry_with(
        "tp-columns-pass",
        &snapshot,
        &[
            ("tp-chrono.rs", third_party("tp-chrono", "chrono", "Yes")),
            ("tp-tokio.rs", third_party("tp-tokio", "tokio", "Indirect")),
            ("tp-serde.rs", third_party("tp-serde", "serde", "No")),
            ("tp-local.rs", third_party("tp-local", "local", "No")),
        ],
    );
    emit(&root).expect("верные значения приняты");
}

/// Расхождение с записью — отказ с вычисленным значением, членом и видом, который его дал; в тексте
/// видно и то, что записано.
#[test]
fn a_mismatch_names_the_computed_rating_and_the_member_that_gave_it() {
    for (tag, snapshot, package, written, needles) in [
        (
            "tp-columns-normal",
            snapshot_publishing("chrono:normal:registry", "yes", "", "no"),
            "chrono",
            "No",
            [
                "`in_product: Rating::No`",
                "Rating::Yes",
                "alpha depends on chrono as normal, published",
            ],
        ),
        (
            "tp-columns-build",
            snapshot_publishing("tokio:build:registry", "yes", "", "no"),
            "tokio",
            "Yes",
            [
                "`in_product: Rating::Yes`",
                "Rating::Indirect",
                "alpha depends on tokio as build, published",
            ],
        ),
        (
            "tp-columns-dev",
            snapshot_publishing("serde:dev:registry", "yes", "", "no"),
            "serde",
            "Yes",
            [
                "`in_product: Rating::Yes`",
                "Rating::No",
                "alpha depends on serde as dev, published",
            ],
        ),
        (
            "tp-columns-unpublished",
            snapshot_publishing("", "yes", "local:normal:path", "no"),
            "local",
            "Yes",
            [
                "`in_product: Rating::Yes`",
                "Rating::No",
                "beta-two depends on local as normal, not published",
            ],
        ),
    ] {
        let error = refusal(emit(&with_one_record(tag, &snapshot, package, written)));
        assert!(
            error.contains(&format!("tp-{package} says")),
            "{tag}: {error}"
        );
        for needle in needles {
            assert!(error.contains(needle), "{tag}: {needle}: {error}");
        }
    }
}

/// Среди нескольких зависимостей берётся сильнейшая: build у публикуемого сильнее normal у
/// непубликуемого, поэтому пакет в обоих — `Indirect`, а не `No`.
#[test]
fn the_strongest_dependency_decides_in_product() {
    let both = snapshot_publishing(
        "chrono:build:registry",
        "yes",
        "chrono:normal:registry",
        "no",
    );
    for (written, expected) in [("Indirect", true), ("Yes", false), ("No", false)] {
        let root = with_one_record("tp-columns-strongest", &both, "chrono", written);
        let result = emit(&root);
        assert_eq!(result.is_ok(), expected, "{written}: {result:?}");
        if !expected {
            let error = refusal(result);
            assert!(error.contains("Rating::Indirect"), "{written}: {error}");
            assert!(
                error.contains("alpha depends on chrono as build"),
                "{written}: {error}"
            );
        }
    }
}

/// При равной силе отказ называет первого по снимку: у обоих членов `No` (dev у публикуемого,
/// normal у непубликуемого), и расхождение с записью называет того, кто стоит в снимке раньше.
#[test]
fn equal_strength_names_the_first_member_of_the_snapshot() {
    for (tag, snapshot, named, other) in [
        (
            "tp-columns-tie-alpha",
            snapshot_publishing("serde:dev:registry", "yes", "serde:normal:registry", "no"),
            "alpha depends on serde as dev, published",
            "beta-two",
        ),
        (
            "tp-columns-tie-beta",
            snapshot_publishing("serde:normal:registry", "no", "serde:dev:registry", "yes"),
            "alpha depends on serde as normal, not published",
            "beta-two",
        ),
    ] {
        let error = refusal(emit(&with_one_record(tag, &snapshot, "serde", "Yes")));
        assert!(error.contains(named), "{tag}: {error}");
        assert!(!error.contains(other), "{tag}: {error}");
    }
}

/// Запись без `in_product:` и со значением не той формы не может доказать «в продукте».
#[test]
fn an_unreadable_or_absent_in_product_is_refused() {
    let snapshot = snapshot_publishing("chrono:normal:registry", "yes", "", "no");
    let bare = "dacc_work::third_party!(\"tp-chrono\", title: NonEmptyStr::new(\"x\"), package: NonEmptyStr::new(\"chrono\"),);\n";
    let constant = "dacc_work::third_party!(\"tp-chrono\", title: NonEmptyStr::new(\"x\"), package: NonEmptyStr::new(\"chrono\"), in_product: PRESENT,);\n";
    for (tag, text) in [("tp-columns-absent", bare), ("tp-columns-const", constant)] {
        let root = registry_with(tag, &snapshot, &[("tp-chrono.rs", text.to_owned())]);
        let error = refusal(emit(&root));
        assert!(
            error.contains("no `in_product:` field written as a plain `Rating::<variant>`"),
            "{tag}: {error}"
        );
    }
}

/// Путь перед `Rating` скан не вычисляет, а пропускает: `dacc::Rating::Yes` — то же значение.
#[test]
fn a_path_before_rating_is_read_as_the_same_value() {
    let snapshot = snapshot_publishing("chrono:normal:registry", "yes", "", "no");
    let text =
        third_party("tp-chrono", "chrono", "Yes").replace("Rating::Yes", "dacc::Rating::Yes");
    let root = registry_with("tp-columns-path", &snapshot, &[("tp-chrono.rs", text)]);
    emit(&root).expect("запись с путём принята");
}

/// Строка из семи полей — промежуточная форма без `publish=` — не снимок: отказ разбора, не молчание.
#[test]
fn a_snapshot_row_of_seven_fields_is_not_read() {
    let seven = "# порождено cargo dacc emit workspace — не править\n\
        alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\text=chrono:normal:registry\n\
        beta-two\tcrates/beta-two\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=alpha:normal\text=\n";
    let root = with_one_record("tp-columns-seven", seven, "chrono", "Yes");
    let error = refusal(emit(&root));
    assert!(
        error.contains("expected six or eight tab-separated fields, found 7"),
        "{error}"
    );
}
