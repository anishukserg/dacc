//! Проекции правила `PatternInventory` (работа w-rule-pattern-inventory): `cargo dacc emit rules`
//! порождает меру в `dacc.rules` и закрепления из поля `inventory` записи в `dacc.allow` члена,
//! чей каталог самый длинный префикс пути. Закрепление не долг: погашения у него нет (в колонке
//! стоит слово `inventory`), и `debt_capacity` его не считает. Снижение числа записывает правка
//! записи и порождение: сам `emit` исходников не читает и числа не меняет.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::TempRepo;

const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";

/// Запись правила: `unsafe {` закреплён списком; режим и закрепления заданы вызывающим.
fn record(mode: &str, pins: &[(&str, usize)]) -> String {
    let entries: String = pins
        .iter()
        .map(|(path, count)| format!("({path:?}, {count}), "))
        .collect();
    format!(
        "dacc_work::rule!(\"r-unsafe\",\n    origin: crate::adr::adr_direct_plan,\n    \
         measure: dacc_rules::Measure::PatternInventory {{\n        pattern: \"unsafe {{\",\n        \
         scope: &[\"src/**\"],\n        production_only: true,\n        mode: \"{mode}\",\n    }},\n    \
         known: &[],\n    inventory: &[{entries}],\n);\n"
    )
}

/// Два члена, снимок рабочего пространства и запись правила с закреплениями.
fn repo(name: &str, mode: &str, pins: &[(&str, usize)]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    repo.write(
        "doc/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    repo.write("doc/rule/r-unsafe.rs", &record(mode, pins));
    repo
}

fn read(repo: &TempRepo, relative: &str) -> String {
    std::fs::read_to_string(repo.path(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

const PINS: [(&str, usize); 3] = [
    ("crates/alpha/src/ffi.rs", 3),
    ("crates/alpha/src/raw.rs", 1),
    ("crates/beta/src/sys.rs", 2),
];

/// Мера попадает в корневой `dacc.rules` без закреплений, закрепления — в `dacc.allow` своего
/// члена с путями от его каталога и словом `inventory` вместо исполнителя долга.
#[test]
fn emit_rules_writes_the_measure_and_the_pins_of_each_member() {
    let repo = repo("emit-inventory-write", "exact", &PINS);
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        read(&repo, "dacc.rules"),
        format!(
            "{HEADER}r-unsafe\tpattern-inventory\tpattern=unsafe {{,scope=src/**,production_only=true,mode=exact\n"
        )
    );
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!("{HEADER}r-unsafe\tsrc/ffi.rs\t3\tinventory\nr-unsafe\tsrc/raw.rs\t1\tinventory\n")
    );
    assert_eq!(
        read(&repo, "crates/beta/dacc.allow"),
        format!("{HEADER}r-unsafe\tsrc/sys.rs\t2\tinventory\n")
    );
    // Повторный запуск и сверка: проекция детерминирована и свежа.
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let check = repo.tool(&["emit", "rules", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// Правка режима, числа или состава закреплений делает проекции устаревшими, пока их не
/// породить заново. Так записывается и снижение числа: правят запись, не проекцию.
#[test]
fn an_edit_of_the_mode_or_the_pins_makes_the_projections_stale_until_emitted() {
    let repo = repo("emit-inventory-stale", "exact", &PINS);
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let lowered = [
        ("crates/alpha/src/ffi.rs", 2),
        ("crates/alpha/src/raw.rs", 1),
        ("crates/beta/src/sys.rs", 2),
    ];
    let removed = [
        ("crates/alpha/src/ffi.rs", 3),
        ("crates/beta/src/sys.rs", 2),
    ];
    for (what, mode, pins) in [
        ("mode", "ratchet-down", &PINS[..]),
        ("lowered count", "exact", &lowered[..]),
        ("removed pin", "exact", &removed[..]),
    ] {
        repo.write("doc/rule/r-unsafe.rs", &record(mode, pins));
        let stale = repo.tool(&["emit", "rules", "--check"]);
        assert_eq!(stale.code, 1, "{what}: {}", stale.output());
        assert!(
            stale.output().contains("rules-stale"),
            "{what}: {}",
            stale.output()
        );
        assert_eq!(repo.tool(&["emit", "rules"]).code, 0, "{what}");
        assert_eq!(repo.tool(&["emit", "rules", "--check"]).code, 0, "{what}");
    }
    // Последняя правка убрала закрепление `raw.rs`: из `dacc.allow` ушла и строка.
    assert_eq!(
        read(&repo, "crates/alpha/dacc.allow"),
        format!("{HEADER}r-unsafe\tsrc/ffi.rs\t3\tinventory\n")
    );
}

/// Закрепление не долг: `debt_capacity` его не считает, а `status` называет долг нулевым.
#[test]
fn pins_are_not_counted_as_known_debt() {
    let repo = repo("emit-inventory-capacity", "exact", &PINS);
    repo.write("dacc.toml", "debt_capacity = \"1\"\n");
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let status = repo.tool(&["status"]);
    assert!(
        status.stdout.contains("known debt 0 of 1"),
        "{}",
        status.output()
    );
}

/// Закрепление на путь вне всех членов — отказ с правилом и этим путём, ничего не записано.
#[test]
fn a_pin_in_no_member_is_refused_by_rule_and_path() {
    let repo = repo("emit-inventory-orphan", "exact", &[("tools/ffi.rs", 1)]);
    let run = repo.tool(&["emit", "rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.output().contains("r-unsafe"), "{}", run.output());
    assert!(run.output().contains("tools/ffi.rs"), "{}", run.output());
    assert!(!repo.path("dacc.rules").exists());
}

/// Негодный режим останавливает порождение с именем файла и параметра, ничего не записано.
#[test]
fn a_bad_mode_is_refused_by_file_and_parameter() {
    for mode in ["Exact", "ratchet_down", ""] {
        let repo = repo("emit-inventory-mode", mode, &PINS);
        let run = repo.tool(&["emit", "rules"]);
        assert_eq!(run.code, 1, "{mode:?}: {}", run.output());
        assert!(run.output().contains("r-unsafe.rs"), "{}", run.output());
        assert!(
            run.output().contains("parameter `mode`"),
            "{mode:?}: {}",
            run.output()
        );
        assert!(!repo.path("dacc.rules").exists(), "{mode:?}");
    }
}
