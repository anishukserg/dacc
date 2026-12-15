//! Обход крейта видит цели cargo кроме библиотеки: `benches/`, `examples/` и `build.rs` (работа
//! w-walk-all-targets, дефект правила rfc-2026-002). Область правила — шаблоны путей от каталога
//! члена, а правило действует во всём члене; файл, которого обход не видел, не судила ни одна
//! мера, и запрещённое в нём проходило. Пары «атака — контроль»: запрещённый шаблон в каждом из
//! трёх мест — нарушение; область `src/**` их по-прежнему не выбирает; тестовая классификация и
//! область применяются к ним как к прочим файлам.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

/// Запрещённое имя из дефекта: старый скрипт его ловил, а `check_crate` — нет.
const FACADE: &str = "pub fn facade_v1() {}\n";

fn forbidden(scope: &[&str], production_only: bool) -> Rule {
    Rule::new(
        "r-facade",
        MeasureBuf::ForbiddenPattern {
            pattern: "facade_v1".to_owned(),
            scope: scope.iter().map(|g| (*g).to_owned()).collect(),
            production_only,
        },
    )
}

fn lines(limit: usize, test_limit: usize) -> Rule {
    let measure = MeasureBuf::parse(
        "file-lines",
        &format!("limit={limit},test_limit={test_limit}"),
    );
    Rule::new("r-size", measure.expect("a valid measure"))
}

fn allow(rule: &str, path: &str, measure: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: "w-debt".to_owned(),
    }
}

/// `n` функций по строке: ровно `n` production-строк.
fn body(n: usize) -> String {
    (0..n).map(|i| format!("pub fn f{i}() {{}}\n")).collect()
}

fn found(path: &str) -> String {
    format!("{path}: r-facade: pattern `facade_v1` forbidden at line 1 — {ACTION}")
}

// --- атака: запрещённое в целях cargo, которых обход не видел ---

/// Запрещённый шаблон в `benches/`, `examples/` и `build.rs` — нарушение, каждый по отдельности,
/// чтобы одно место не прятало другое; вложенный каталог цели (`benches/suite/main.rs`) тоже.
#[test]
fn a_forbidden_pattern_in_benches_examples_or_the_build_script_is_a_violation() {
    for path in [
        "benches/zz.rs",
        "benches/suite/main.rs",
        "examples/zz.rs",
        "examples/demo/main.rs",
        "build.rs",
    ] {
        let f = Fixture::new();
        f.file("src/lib.rs", "").file(path, FACADE);
        let v = f.check(&[forbidden(&["**"], true)], &[]);
        assert_eq!(v.errors, [found(path)], "{path}");
        assert_eq!(v.files, 2, "{path}");
    }
}

/// Все три места вместе: по ошибке на файл, пути от каталога крейта, порядок по именам.
#[test]
fn all_three_places_are_named_at_once() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/zz.rs", FACADE)
        .file("examples/zz.rs", FACADE)
        .file("build.rs", FACADE);
    let v = f.check(&[forbidden(&["**"], true)], &[]);
    assert_eq!(
        v.errors,
        [
            found("benches/zz.rs"),
            found("build.rs"),
            found("examples/zz.rs")
        ]
    );
    assert_eq!(v.files, 4);
}

/// Область по пути выбирает эти файлы, как любые другие: `benches/**` не пуста, пока бенч есть, и
/// пуста без него — отказ калитки `rule-scope-empty` держится на этом счёте.
#[test]
fn a_scope_naming_benches_selects_the_bench_files() {
    let f = Fixture::new();
    f.file("src/lib.rs", "").file("benches/zz.rs", FACADE);
    let rule = [forbidden(&["benches/**"], true)];
    let v = f.check(&rule, &[]);
    assert_eq!(v.errors, [found("benches/zz.rs")]);
    assert_eq!(v.scope_files.get("r-facade"), Some(&1));

    let f = Fixture::new();
    f.file("src/lib.rs", "").file("examples/zz.rs", FACADE);
    let v = f.check(&rule, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert_eq!(v.scope_files.get("r-facade"), Some(&0));
}

/// Область у мер без собственной области (`FileLines`) выбирает цели так же.
#[test]
fn a_rule_scope_selects_the_targets_of_a_measure_without_its_own_scope() {
    let f = Fixture::new();
    f.file("src/lib.rs", &body(8))
        .file("benches/zz.rs", &body(8))
        .file("examples/zz.rs", &body(8))
        .file("build.rs", &body(8));
    let rule = lines(5, 30).with_scope(&["benches/**", "build.rs"]);
    let v = f.check(&[rule], &[]);
    assert_eq!(
        v.errors,
        [
            format!("benches/zz.rs: r-size: 8 production lines, limit 5 — {ACTION}"),
            format!("build.rs: r-size: 8 production lines, limit 5 — {ACTION}"),
        ]
    );
    assert_eq!(v.scope_files.get("r-size"), Some(&2));
}

// --- контроль: область `src/**` их не выбирает ---

/// Правило с областью `src/**` по-прежнему не видит ни одной из целей, и счёт его файлов — только
/// `src/`: сужение области остаётся способом не судить цели.
#[test]
fn a_src_scope_still_does_not_see_the_targets() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/zz.rs", FACADE)
        .file("examples/zz.rs", FACADE)
        .file("build.rs", FACADE);
    let v = f.check(&[forbidden(&["src/**"], true)], &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert_eq!(v.scope_files.get("r-facade"), Some(&1));
    // Обход их видит — это число файлов крейта, а не правила.
    assert_eq!(v.files, 4);
}

/// Контроль: без запрещённого шаблона цели чисты, и обход ничего не добавляет к вердикту.
#[test]
fn clean_targets_add_no_errors() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/zz.rs", "pub fn bench() {}\n")
        .file("examples/zz.rs", "fn main() {}\n")
        .file("build.rs", "fn main() {}\n");
    let v = f.check(&[forbidden(&["**"], true)], &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert_eq!(v.files, 4);
}

// --- классификация тестов: цели — production, пока правило не скажет иное ---

/// `benches/` и `examples/` не тесты: предел строк для них производственный, и запрещённое в них
/// ищется при `production_only`. Тестовыми их делает только поле `tests` правила.
#[test]
fn benches_and_examples_are_production_unless_the_rule_says_otherwise() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/zz.rs", &format!("{FACADE}{}", body(7)))
        .file("examples/zz.rs", &format!("{FACADE}{}", body(7)))
        .file("build.rs", &format!("{FACADE}{}", body(7)));

    let plain = [forbidden(&["**"], true), lines(5, 30)];
    let v = f.check(&plain, &[]);
    for path in ["benches/zz.rs", "build.rs", "examples/zz.rs"] {
        assert!(v.errors.contains(&found(path)), "{:?}", v.errors);
        let size = format!("{path}: r-size: 8 production lines, limit 5 — {ACTION}");
        assert!(v.errors.contains(&size), "{:?}", v.errors);
    }
    assert_eq!(v.errors.len(), 6, "{:?}", v.errors);

    // Поле `tests` делает тестовыми benches: предел тестовый, а `production_only` шаблон пропускает.
    let tests = [
        forbidden(&["**"], true).with_tests(&["benches/**"]),
        lines(5, 30).with_tests(&["benches/**"]),
    ];
    let v = f.check(&tests, &[]);
    assert_eq!(
        v.errors,
        [
            found("build.rs"),
            format!("build.rs: r-size: 8 production lines, limit 5 — {ACTION}"),
            found("examples/zz.rs"),
            format!("examples/zz.rs: r-size: 8 production lines, limit 5 — {ACTION}"),
        ]
    );
    // Правило, чьи тестовые пути проглотили все цели области, ничего в ней не сканирует.
    let swallowed = [forbidden(&["benches/**"], true).with_tests(&["benches/**"])];
    assert_eq!(
        f.check(&swallowed, &[]).scope_files.get("r-facade"),
        Some(&0)
    );
}

// --- именование и разбор ---

/// Меры по имени файла судят цели так же: `mod.rs` в `examples/` и номерная часть в `benches/`.
#[test]
fn naming_measures_judge_the_targets() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("examples/util/mod.rs", "")
        .file("benches/part_01.rs", "");
    let rules = [
        Rule::new("r-mod", MeasureBuf::NoModRs),
        Rule::new("r-numbered", MeasureBuf::NoNumberedParts),
    ];
    let v = f.check(&rules, &[]);
    assert_eq!(
        v.errors,
        [
            format!(
                "benches/part_01.rs: r-numbered: numbered part file `part_<digits>.rs` — {ACTION}"
            ),
            format!("examples/util/mod.rs: r-mod: mod.rs file — {ACTION}"),
        ]
    );
}

/// Fail-closed: цель, которая не разбирается, — ошибка при любом наборе правил, как и файл в
/// `src/`; раньше её никто не читал.
#[test]
fn an_unparsable_target_is_an_error() {
    let f = Fixture::new();
    f.file("src/lib.rs", "").file("build.rs", "fn main( {\n");
    let v = f.check(&[forbidden(&["src/**"], true)], &[]);
    assert_eq!(v.errors.len(), 1, "{:?}", v.errors);
    assert!(
        v.errors[0].starts_with("build.rs: check: cannot parse file"),
        "{:?}",
        v.errors
    );
}

/// Не `.rs`, вложенный пакет и каталог с именем `build.rs` целями не считаются.
#[test]
fn only_rust_files_of_the_crate_are_targets() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/data.txt", FACADE)
        .file("examples/sub/Cargo.toml", "[package]\n")
        .file("examples/sub/src/lib.rs", FACADE)
        .file("build.rs/notes.rs", FACADE);
    let v = f.check(&[forbidden(&["**"], true)], &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert_eq!(v.files, 1);
}

// --- известный долг и корень в каталоге крейта ---

/// Запись долга на файл цели принимается: вхождения в `benches/` и `build.rs` — известный долг
/// проекта, и двусторонний храповик держит и их.
#[test]
fn known_debt_on_a_target_is_ratcheted_like_any_file() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("benches/zz.rs", FACADE)
        .file("build.rs", &format!("{FACADE}{FACADE}"));
    let rule = [forbidden(&["**"], true)];
    let debt = [
        allow("r-facade", "benches/zz.rs", 1),
        allow("r-facade", "build.rs", 2),
    ];
    let v = f.check(&rule, &debt);
    assert!(v.is_ok(), "{:?}", v.errors);

    // Мера ниже записанной — понизить запись; запись на цель без нарушения — удалить.
    let stale = [
        allow("r-facade", "benches/zz.rs", 3),
        allow("r-facade", "build.rs", 2),
        allow("r-facade", "examples/none.rs", 1),
    ];
    let v = f.check(&rule, &stale);
    assert_eq!(
        v.errors,
        [
            "benches/zz.rs: r-facade: measure 1 is below the recorded 3 — lower the allow entry to 1".to_owned(),
            "examples/none.rs: r-facade: allow entry names a file that is not among the scanned sources — remove the entry".to_owned(),
        ]
    );
}

/// Корень в каталоге крейта (`lib.rs`): обход и без того охватывает весь каталог, и цели не
/// считаются дважды — ни в числе файлов, ни в ошибках.
#[test]
fn a_root_in_the_crate_directory_counts_each_target_once() {
    let f = Fixture::new();
    f.file("lib.rs", "")
        .file("benches/zz.rs", FACADE)
        .file("examples/zz.rs", FACADE)
        .file("build.rs", FACADE)
        .file("tests/t.rs", "");
    let v = f.check_root("lib.rs", &[forbidden(&["**"], true)], &[]);
    assert_eq!(
        v.errors,
        [
            found("benches/zz.rs"),
            found("build.rs"),
            found("examples/zz.rs")
        ]
    );
    assert_eq!(v.files, 5);
}
