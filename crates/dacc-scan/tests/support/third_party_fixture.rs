//! Реестр с записями `third_party!` и снимком со сторонними прямыми зависимостями
//! (ADR-2026-082, работа w-component-direct-deps): строки и записи для проверки полноты.
//! Каталог реестра и записи компонентов строит `fixture` самого теста; здесь только то, что
//! касается сторонних зависимостей.

use std::{error::Error, fs, path::Path};

#[path = "snapshot_row.rs"]
mod snapshot_row;

/// Снимок двух членов, оба публикуемые: у каждого поле `ext=` задаёт тест.
pub(crate) fn snapshot(alpha_ext: &str, beta_ext: &str) -> String {
    snapshot_publishing(alpha_ext, "yes", beta_ext, "yes")
}

/// Снимок двух членов с полями `ext=` и `publish=` (`yes` или `no`) у каждого: единственное
/// место, где тесты проверки записей пишут строку снимка 1.2.0.
pub(crate) fn snapshot_publishing(
    alpha_ext: &str,
    alpha_publish: &str,
    beta_ext: &str,
    beta_publish: &str,
) -> String {
    let alpha = snapshot_row::row(
        "alpha",
        "crates/alpha",
        ["workspace", "no", "", alpha_ext, alpha_publish],
    );
    let beta = snapshot_row::row(
        "beta-two",
        "crates/beta-two",
        ["workspace", "no", "alpha:normal", beta_ext, beta_publish],
    );
    format!("# порождено cargo dacc emit workspace — не править\n{alpha}{beta}")
}

/// Запись `third_party!` с пакетом `package` и «в продукте» `in_product` (имя варианта `Rating`);
/// остальные оценки скан не судит.
pub(crate) fn record(id: &str, package: &str, in_product: &str) -> String {
    format!(
        "dacc_work::third_party!(\"{id}\",\n    title: NonEmptyStr::new(\"Что даёт {package}\"),\n    \
         package: NonEmptyStr::new(\"{package}\"),\n    in_product: Rating::{in_product},\n    \
         attack_surface: Rating::No,\n    security_function: Rating::No,\n    \
         rationale: NonEmptyStr::new(\"Зачем {package}\"),\n);\n"
    )
}

/// Кладёт записи в каталог `third_party` реестра `root`: имя файла и текст.
pub(crate) fn put(root: &Path, records: &[(&str, String)]) -> Result<(), Box<dyn Error>> {
    let dir = root.join("third_party");
    fs::create_dir_all(&dir)?;
    for (name, text) in records {
        fs::write(dir.join(name), text)?;
    }
    Ok(())
}

/// Текст отказа сборки; сборка без отказа даёт пустую строку, и проверка подстроки её провалит.
pub(crate) fn refusal(result: Result<(), dacc_scan::ScanError>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}
