//! Долг продукта (решение 62): ключ `debt_ids` в `dacc.toml` указывает плоский
//! файл идентификаторов, а скан реестра порождает из него модуль `debt` —
//! константу `DebtRef` на каждый идентификатор и таблицу статусов.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);";

/// Корень «продукта» с `dacc.toml` и файлом идентификаторов, а в нём реестр
/// `registry/` с пустыми каталогами записей. Ближайший `dacc.toml` побеждает,
/// поэтому чужой файл настройки выше по дереву фикстуре не мешает.
fn fixture(tag: &str, config: &str, ids: Option<&str>) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-debt")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
    ] {
        fs::create_dir_all(root.join("registry").join(dir)).expect("каталог создан");
    }
    fs::create_dir_all(root.join("out")).expect("каталог вывода создан");
    fs::write(root.join("registry/adr/adr-direct-plan.rs"), ACTIVE).expect("запись создана");
    fs::write(root.join("dacc.toml"), config).expect("настройка записана");
    if let Some(ids) = ids {
        fs::write(root.join("debt.ids"), ids).expect("файл идентификаторов записан");
    }
    root
}

fn emit(root: &Path) -> Result<String, dacc_scan::ScanError> {
    let out = root.join("out");
    dacc_scan::emit_registry(&root.join("registry"), &[], &out)?;
    let debt = out.join("debt.rs");
    fs::read_to_string(&debt)
        .map_err(|error| dacc_scan::ScanError::Io(format!("{}: {error}", debt.display())))
}

const CONFIG: &str = "debt_ids = \"debt.ids\"\n";

/// Константа на каждый идентификатор и таблица статусов.
#[test]
fn ids_file_generates_constants_and_status_table() {
    let root = fixture(
        "ok",
        CONFIG,
        Some("TD-2026-0859\topen\nTD-2026-0001\tclosed\n"),
    );
    let code = emit(&root).expect("годный файл отвергнут");
    assert!(
        code.contains("pub const TD_2026_0859: DebtRef = DebtRef::__from_scan(\"TD-2026-0859\");"),
        "{code}"
    );
    assert!(
        code.contains("pub const TD_2026_0001: DebtRef = DebtRef::__from_scan(\"TD-2026-0001\");"),
        "{code}"
    );
    assert!(
        code.contains("pub const STATUS: &[(DebtRef, DebtStatus)] = &["),
        "{code}"
    );
    assert!(code.contains("(TD_2026_0859, DebtStatus::Open)"), "{code}");
    assert!(
        code.contains("(TD_2026_0001, DebtStatus::Closed)"),
        "{code}"
    );
}

/// Идентификатор с ведущей цифрой получает приставку `_`.
#[test]
fn leading_digit_is_prefixed() {
    let root = fixture("digit", CONFIG, Some("2026.7\topen\n"));
    let code = emit(&root).expect("годный файл отвергнут");
    assert!(code.contains("pub const _2026_7: DebtRef"), "{code}");
}

/// Отказ называет файл и строку.
fn assert_refused(tag: &str, ids: &str, line: usize, reason: &str) {
    let root = fixture(tag, CONFIG, Some(ids));
    let err = emit(&root).expect_err("негодный файл принят");
    let text = err.to_string();
    let file = root.join("debt.ids").display().to_string();
    assert!(
        text.contains(&format!("{file}:{line}")),
        "нет «{file}:{line}»: {text}"
    );
    assert!(text.contains(reason), "нет «{reason}»: {text}");
}

#[test]
fn unknown_status_is_refused() {
    assert_refused("status", "TD-1\topen\nTD-2\tpending\n", 2, "unknown status");
}

#[test]
fn missing_tab_is_refused() {
    assert_refused("tab", "TD-1 open\n", 1, "tab");
}

#[test]
fn duplicate_id_is_refused() {
    assert_refused(
        "dup",
        "TD-1\topen\nTD-2\topen\nTD-1\tclosed\n",
        3,
        "duplicate",
    );
}

/// Два идентификатора, дающих одно имя константы, — отказ, а не молчаливая
/// перезапись.
#[test]
fn colliding_identifiers_are_refused() {
    assert_refused("collide", "TD-1\topen\ntd.1\topen\n", 2, "TD_1");
}

/// Путь файла за пределами каталога настройки отвергается.
#[test]
fn path_outside_the_repository_is_refused() {
    let root = fixture("outside", "debt_ids = \"../debt.ids\"\n", None);
    let err = emit(&root).expect_err("путь наружу принят");
    assert!(err.to_string().contains("dacc.toml"), "{err}");
}

/// Файл, названный ключом, но отсутствующий, — ошибка с его именем.
#[test]
fn missing_ids_file_is_refused() {
    let root = fixture("missing", CONFIG, None);
    let err = emit(&root).expect_err("отсутствующий файл принят");
    assert!(err.to_string().contains("debt.ids"), "{err}");
}

/// Без ключа модуль есть, но пуст; прочие ключи настройки скан не читает.
#[test]
fn no_key_means_an_empty_module() {
    let root = fixture("empty", "doctest_floor = \"40\"\nanything = \"x\"\n", None);
    let code = emit(&root).expect("реестр без ключа отвергнут");
    assert!(code.contains("pub mod debt"), "{code}");
    assert!(
        code.contains("pub const STATUS: &[(DebtRef, DebtStatus)] = &[];"),
        "{code}"
    );
    assert!(!code.contains("pub const TD_"), "{code}");
}
