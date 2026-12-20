//! Реестр с записями `third_party!` и снимком со сторонними прямыми зависимостями
//! (ADR-2026-082, работа w-component-direct-deps): строки и записи для проверки полноты.
//! Каталог реестра и записи компонентов строит `fixture` самого теста; здесь только то, что
//! касается сторонних зависимостей.

use std::{error::Error, fs, path::Path};

/// Снимок двух членов: у каждого поле `ext=` задаёт тест.
pub(crate) fn snapshot(alpha_ext: &str, beta_ext: &str) -> String {
    format!(
        "# порождено cargo dacc emit workspace — не править\n\
         alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\text={alpha_ext}\n\
         beta-two\tcrates/beta-two\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=alpha:normal\text={beta_ext}\n"
    )
}

/// Запись `third_party!` с пакетом `package`.
pub(crate) fn record(id: &str, package: &str) -> String {
    format!(
        "dacc_work::third_party!(\"{id}\",\n    title: NonEmptyStr::new(\"Что даёт {package}\"),\n    \
         package: NonEmptyStr::new(\"{package}\"),\n);\n"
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
