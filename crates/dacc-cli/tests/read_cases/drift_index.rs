//! Drift-индекс как управляющая метрика (гипотеза H1, решение 52): метрика
//! `cargo dacc metrics` печатает число осиротевших якорей тем же счётчиком,
//! что и `cargo dacc drift`. Порог H1: индекс растёт на введённом дрейфе и
//! возвращается к нулю после устранения в том же дереве.

use crate::common;

use common::TempRepo;

/// Репозиторий с размеченным якорем в crates и записью, на него не
/// ссылающейся: дрейф введён.
fn drift_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "crates/probe/src/lib.rs",
        "#[dacc_derive::doc_anchor(id = \"anchor-x\")]\npub struct X;\n",
    );
    repo.write(
        "doc/adr/adr-0001.rs",
        "adr!(\n    title: \"Решение\",\n);\n",
    );
    repo.write("doc/work/README.md", "работы\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): база"]);
    repo
}

/// Индекс растёт на введённом дрейфе: осиротевший якорь посчитан метрикой и
/// назван командой drift — тем же счётчиком.
#[test]
fn the_drift_index_counts_an_orphaned_anchor() {
    let repo = drift_repo("drift-counts");

    let metrics = repo.tool(&["metrics"]);
    assert_eq!(metrics.code, 0, "{}", metrics.output());
    assert!(
        metrics.stdout.contains("drift: 1 orphaned anchors"),
        "{}",
        metrics.output()
    );

    let drift = repo.tool(&["drift"]);
    assert_eq!(drift.code, 0, "{}", drift.output());
    assert!(drift.stdout.contains("anchor-x"), "{}", drift.output());
}

/// Индекс возвращается к нулю после устранения дрейфа: запись реестра
/// начинает ссылаться на якорь, и тот же счётчик перестаёт его считать.
#[test]
fn the_drift_index_returns_to_zero_when_the_anchor_is_referenced() {
    let repo = drift_repo("drift-drops");
    repo.write(
        "doc/adr/adr-0001.rs",
        "adr!(\n    title: \"Решение\",\n    code_refs: &[anchor::anchor_x],\n);\n",
    );

    let metrics = repo.tool(&["metrics"]);
    assert_eq!(metrics.code, 0, "{}", metrics.output());
    assert!(
        metrics.stdout.contains("drift: 0 orphaned anchors"),
        "{}",
        metrics.output()
    );

    let drift = repo.tool(&["drift"]);
    assert_eq!(drift.code, 0, "{}", drift.output());
    assert!(drift.stdout.contains("no drift"), "{}", drift.output());
}

/// Тестовый модуль (*_tests.rs) не участвует в drift-индексе: его якоря —
/// фикстуры, а не дрейф кода (работа w-drift-scan-precision). Реальный якорь
/// в обычном исходнике остаётся осиротевшим и называется.
#[test]
fn the_drift_index_skips_test_fixtures() {
    let repo = drift_repo("drift-fixtures");
    repo.write(
        "crates/probe/src/probe_tests.rs",
        "#[dacc_derive::doc_anchor(id = \"fixture-x\")]\npub struct Fixture;\n",
    );

    let drift = repo.tool(&["drift"]);
    assert_eq!(drift.code, 0, "{}", drift.output());
    assert!(
        !drift.stdout.contains("fixture-x"),
        "фикстура *_tests.rs не считается дрейфом: {}",
        drift.output()
    );
    assert!(drift.stdout.contains("anchor-x"), "{}", drift.output());
}

/// Тестовый файл — любая из трёх форм CONTRIBUTING: под каталогом tests/ и с
/// именем tests.rs drift-индекс тоже не считает (работа w-1-1-0-anchor-forms;
/// до неё распознавалась только *_tests.rs, и фикстура
/// crates/dacc/tests/facade.rs называлась дрейфом на чистом дереве).
/// Реальный якорь в обычном исходнике остаётся осиротевшим и называется.
#[test]
fn the_drift_index_skips_every_test_file_form() {
    let repo = drift_repo("drift-forms");
    repo.write(
        "crates/probe/tests/facade.rs",
        "#[dacc_derive::doc_anchor(id = \"fixture-in-tests-dir\")]\npub struct InDir;\n",
    );
    repo.write(
        "crates/probe/src/tests.rs",
        "#[dacc_derive::doc_anchor(id = \"fixture-named-tests\")]\npub struct NamedTests;\n",
    );

    let drift = repo.tool(&["drift"]);
    assert_eq!(drift.code, 0, "{}", drift.output());
    assert!(
        !drift.stdout.contains("fixture-in-tests-dir"),
        "фикстура под tests/ не считается дрейфом: {}",
        drift.output()
    );
    assert!(
        !drift.stdout.contains("fixture-named-tests"),
        "фикстура tests.rs не считается дрейфом: {}",
        drift.output()
    );
    assert!(drift.stdout.contains("anchor-x"), "{}", drift.output());

    let metrics = repo.tool(&["metrics"]);
    assert_eq!(metrics.code, 0, "{}", metrics.output());
    assert!(
        metrics.stdout.contains("drift: 1 orphaned anchors"),
        "счётчик метрики называет только реальный якорь: {}",
        metrics.output()
    );
}
