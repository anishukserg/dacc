//! Шаги повышения версии, поставляемые с инструментом (работа w-upgrade-steps-shipped).
//!
//! Записи `doc/upgrade/*.rs` лежат только в реестре DACC, а `cargo dacc upgrade` зовут
//! проекты, у которых этого реестра нет. Поэтому записи входят в бинарь инструмента: один
//! файл `crates/dacc-cli/upgrade-steps.txt` подключается `include_str!`. Он состоит из
//! файлов записей подряд; каждому предшествует строка [`SEPARATOR`] с именем файла, по ней
//! инструмент делит текст обратно и разбирает каждую запись тем же разбором, что и записи
//! реестра дерева (`UpgradeRecord::parse`): второго разбора нет.
//!
//! Файл порождает бинарь `export` вместе с сайтом (`regen_command` перепорождает его при
//! каждом коммите, а `commit` включает тронутый файл в коммит без называния в путях);
//! свежесть держит тест этого крейта. Путь файла не в `derived_paths`: файл входит в бинарь,
//! и правка в нём не должна проходить мимо привязки ревью, поэтому коммит записи upgrade
//! вместе с файлом идёт ярусом коммита, а не ярусом записей.

use std::fs;
use std::io;
use std::path::Path;

/// Каталог записей от корня репозитория.
pub const RECORDS_DIR: &str = "doc/upgrade";

/// Файл поставки от корня репозитория: он в пакете `dacc-cli`, иначе `include_str!` не
/// увидел бы его в собранном из пакета крейте.
pub const SHIPPED_PATH: &str = "crates/dacc-cli/upgrade-steps.txt";

/// Начало строки-разделителя: за ним до конца строки идёт имя файла записи. Строка
/// начинается с `//`, поэтому файл читается как подряд идущий Rust.
pub const SEPARATOR: &str = "//// dacc-upgrade-step: ";

/// Записи каталога: имя файла `*.rs` и его текст, по имени файла. Отсутствующий каталог —
/// ошибка: у реестра DACC записи есть всегда.
///
/// # Errors
///
/// Каталог или файл не прочитан.
pub fn read_records(dir: &Path) -> io::Result<Vec<(String, String)>> {
    let mut records = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        records.push((name, fs::read_to_string(&path)?));
    }
    records.sort();
    Ok(records)
}

/// Текст файла поставки: записи подряд, у каждой своя строка-разделитель. Запись без
/// конечного перевода строки получает его: следующий разделитель стоит в начале строки.
///
/// # Errors
///
/// Имя записи не одна строка, либо в тексте записи есть строка, похожая на разделитель:
/// инструмент поделил бы текст не по тем границам.
pub fn render(records: &[(String, String)]) -> Result<String, String> {
    let mut out = String::new();
    for (name, text) in records {
        if name.is_empty() || name.contains(['\n', '\r']) {
            return Err(format!("the record file name {name:?} is not one line"));
        }
        if text.lines().any(|line| line.starts_with(SEPARATOR)) {
            return Err(format!(
                "{name} holds a line that begins with the separator {SEPARATOR:?}"
            ));
        }
        out.push_str(SEPARATOR);
        out.push_str(name);
        out.push('\n');
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    Ok(out)
}

/// Чем файл поставки расходится с записями каталога: `None`, если совпадает. Ответ
/// называет запись (изменена, выпала, лишняя) и команду, которая исправляет расхождение.
#[must_use]
pub fn stale(shipped: &str, records: &[(String, String)]) -> Option<String> {
    let expected = match render(records) {
        Ok(expected) => expected,
        Err(problem) => return Some(problem),
    };
    if shipped == expected {
        return None;
    }
    let held: Vec<&str> = shipped
        .lines()
        .filter_map(|line| line.strip_prefix(SEPARATOR))
        .collect();
    let mut faults: Vec<String> = Vec::new();
    for record in records {
        let name = &record.0;
        let block = render(std::slice::from_ref(record)).unwrap_or_default();
        if !held.contains(&name.as_str()) {
            faults.push(format!("{name} is missing from the file"));
        } else if !shipped.contains(&block) {
            faults.push(format!("{name} was changed after the file was written"));
        }
    }
    for name in &held {
        if !records.iter().any(|(known, _)| known == name) {
            faults.push(format!("{name} is in the file, but not in {RECORDS_DIR}"));
        }
    }
    if faults.is_empty() {
        faults.push("the records are the same, but their order or separators differ".to_owned());
    }
    Some(format!(
        "{SHIPPED_PATH} is stale: {}. The file is generated: run `cargo dacc emit all` \
         (its regen_command runs `cargo run -q -p dacc-doc --bin export -- markdown`) and \
         commit the file",
        faults.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, text: &str) -> (String, String) {
        (name.to_owned(), text.to_owned())
    }

    fn two() -> Vec<(String, String)> {
        vec![record("u-a.rs", "first\n"), record("u-b.rs", "second\n")]
    }

    /// Файл — записи подряд, у каждой своя строка-разделитель.
    #[test]
    fn the_file_is_the_records_one_after_another() {
        let text = render(&two()).expect("render");
        assert_eq!(
            text,
            "//// dacc-upgrade-step: u-a.rs\nfirst\n//// dacc-upgrade-step: u-b.rs\nsecond\n"
        );
        assert_eq!(render(&[]).expect("render"), "");
        let bare = render(&[record("u-c.rs", "no newline")]).expect("render");
        assert_eq!(bare, "//// dacc-upgrade-step: u-c.rs\nno newline\n");
    }

    /// Свежий файл расхождения не имеет.
    #[test]
    fn a_fresh_file_is_not_stale() {
        let shipped = render(&two()).expect("render");
        assert_eq!(stale(&shipped, &two()), None);
    }

    /// Запись изменена без перепорождения: ответ называет запись и команду, которая исправляет.
    #[test]
    fn a_changed_record_is_named_with_the_way_to_fix_it() {
        let shipped = render(&two()).expect("render");
        let changed = vec![
            record("u-a.rs", "first, edited\n"),
            record("u-b.rs", "second\n"),
        ];
        let message = stale(&shipped, &changed).expect("stale");
        assert!(message.contains("u-a.rs was changed"), "{message}");
        assert!(!message.contains("u-b.rs"), "{message}");
        assert!(message.contains("cargo dacc emit all"), "{message}");
        assert!(message.contains(SHIPPED_PATH), "{message}");
    }

    /// Запись выпала из файла, либо в файле осталась запись, которой в каталоге уже нет.
    #[test]
    fn a_dropped_and_a_leftover_record_are_named() {
        let shipped = render(&two()).expect("render");
        let grown = vec![
            record("u-a.rs", "first\n"),
            record("u-b.rs", "second\n"),
            record("u-c.rs", "third\n"),
        ];
        let dropped = stale(&shipped, &grown).expect("stale");
        assert!(
            dropped.contains("u-c.rs is missing from the file"),
            "{dropped}"
        );
        let gone = stale(&shipped, &two()[..1]).expect("stale");
        assert!(
            gone.contains("u-b.rs is in the file, but not in doc/upgrade"),
            "{gone}"
        );
    }

    /// Те же записи в другом порядке — расхождение, названное как есть.
    #[test]
    fn the_same_records_in_another_order_are_stale() {
        let mut reversed = two();
        reversed.reverse();
        let shipped = render(&reversed).expect("render");
        let message = stale(&shipped, &two()).expect("stale");
        assert!(message.contains("order or separators"), "{message}");
    }

    /// Строка, похожая на разделитель, внутри записи — отказ порождения: инструмент поделил
    /// бы текст не по тем границам.
    #[test]
    fn a_separator_inside_a_record_is_refused() {
        let hostile = record("u-x.rs", "a\n//// dacc-upgrade-step: u-y.rs\nb\n");
        assert!(render(&[hostile]).is_err());
        assert!(render(&[record("two\nlines.rs", "x\n")]).is_err());
    }
}
