//! Контракт ошибки скана для потребителя: это `std::error::Error`, и ошибка
//! разбора называет путь файла, строку и столбец.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use std::fs;

fn assert_error<E: std::error::Error>() {}

/// ScanError пригоден для `?` в `Box<dyn Error>` — build.rs потребителя.
#[test]
fn scan_error_is_a_std_error() {
    assert_error::<dacc_scan::ScanError>();
}

/// Синтаксическая ошибка записи сообщает путь файла, строку и столбец.
#[test]
fn parse_error_reports_path_line_and_column() {
    let dir = std::env::temp_dir().join(format!("dacc-scan-error-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("каталог создан");
    // Ошибка на четвёртой строке: незакрытая скобка в сигнатуре.
    fs::write(
        dir.join("adr-broken.rs"),
        "// запись\n\ndacc_knowledge::adr!(status: DocStatus::Active,);\nfn broken( {\n",
    )
    .expect("запись создана");

    let err = dacc_scan::scan_decisions(&dir).expect_err("синтаксическая ошибка принята");
    let text = err.to_string();
    let path = dir.join("adr-broken.rs").display().to_string();
    assert!(text.contains(&path), "нет пути файла {path}: {text}");
    // Позиция в форме `путь:строка:столбец`.
    let tail = text
        .split_once(&format!("{path}:"))
        .map(|(_, rest)| rest.to_owned())
        .unwrap_or_default();
    let mut parts = tail.split(':');
    let line: usize = parts.next().and_then(|p| p.parse().ok()).expect(&text);
    let column: usize = parts.next().and_then(|p| p.parse().ok()).expect(&text);
    assert!(line >= 4, "строка ошибки {line}: {text}");
    assert!(column >= 1, "столбец ошибки {column}: {text}");
    let _ = fs::remove_dir_all(&dir);
}
