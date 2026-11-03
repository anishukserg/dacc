//! Шаги повышения версии, поставляемые с инструментом (работа w-upgrade-steps-shipped).
//!
//! Записи `upgrade!` о шагах DACC лежат в реестре DACC, а `cargo dacc upgrade` зовёт проект,
//! у которого этого реестра нет. Поэтому те же записи входят в бинарь: файл
//! `upgrade-steps.txt` крейта подключается `include_str!` и состоит из файлов
//! `doc/upgrade/*.rs` подряд, каждому предшествует строка-разделитель с именем файла. Файл
//! порождает бинарь `export` крейта `dacc-doc` вместе с сайтом (`regen_command`), а свежесть
//! держит тест того крейта. Каждый кусок разбирается тем же разбором, что файлы записей
//! реестра дерева, — [`UpgradeRecord::parse`]: второго разбора нет.

use crate::work_upgrade::{ordered, UpgradeRecord};

/// Файл поставки: записи DACC, порождённые из `doc/upgrade`.
const SHIPPED: &str = include_str!("../upgrade-steps.txt");

/// Начало строки-разделителя: за ним до конца строки идёт имя файла записи. Та же строка,
/// что `SEPARATOR` в `dacc_doc::upgrade_steps`, которая пишет файл; расхождение видно сразу:
/// записей не окажется, и тест, сверяющий поставку с реестром DACC, упадёт.
const SEPARATOR: &str = "//// dacc-upgrade-step: ";

/// Делит текст файла поставки на куски: имя файла записи и её текст. Строки до первого
/// разделителя ничьи и отбрасываются.
fn split(text: &str) -> Vec<(String, String)> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.strip_prefix(SEPARATOR) {
            parts.push((
                name.trim_end_matches(['\r', '\n']).to_owned(),
                String::new(),
            ));
        } else if let Some((_, body)) = parts.last_mut() {
            body.push_str(line);
        }
    }
    parts
}

/// Записи, поставляемые с инструментом, в порядке ответа `upgrade`.
pub(crate) fn shipped() -> Vec<UpgradeRecord> {
    ordered(parse(SHIPPED))
}

/// Записи текста файла поставки; кусок, который не читается как запись, пропускается, как
/// пропускает его чтение каталога.
fn parse(text: &str) -> Vec<UpgradeRecord> {
    split(text)
        .iter()
        .filter_map(|(name, body)| UpgradeRecord::parse(body, name))
        .collect()
}

/// Текст поставляемой записи по идентификатору (имя файла без расширения); `None` — такой
/// записи инструмент не поставляет.
pub(crate) fn text_of(id: &str) -> Option<String> {
    let file = format!("{id}.rs");
    split(SHIPPED)
        .into_iter()
        .find(|(name, _)| *name == file)
        .map(|(_, body)| body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(slug: &str, to: &str) -> String {
        format!(
            "dacc_work::upgrade!(\"{slug}\",\n    from: NonEmptyStr::new(\"0.0.1\"),\n    to: NonEmptyStr::new(\"{to}\"),\n    subject: NonEmptyStr::new(\"s {slug}\"),\n    how: NonEmptyStr::new(\"h\"),\n);\n"
        )
    }

    /// Текст делится по строкам-разделителям; имя без конца строки, тело — как в файле;
    /// ничьи строки до первого разделителя отброшены.
    #[test]
    fn the_text_is_split_by_its_separator_lines() {
        let text = format!(
            "stray\n{SEPARATOR}u-a.rs\n{}{SEPARATOR}u-b.rs\r\nbody b\n",
            record("u-a", "0.2.0")
        );
        let parts = split(&text);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], ("u-a.rs".to_owned(), record("u-a", "0.2.0")));
        assert_eq!(parts[1], ("u-b.rs".to_owned(), "body b\n".to_owned()));
        assert_eq!(split("").len(), 0);
        assert_eq!(split("no separator\n").len(), 0);
    }

    /// Куски разбираются как записи и идут в порядке ответа: по версии, затем по имени
    /// файла; кусок, который не запись, пропущен.
    #[test]
    fn the_pieces_are_parsed_as_records_in_the_order_of_the_answer() {
        let text = format!(
            "{SEPARATOR}u-z.rs\n{}{SEPARATOR}u-junk.rs\nnot a record\n{SEPARATOR}u-a.rs\n{}{SEPARATOR}u-b.rs\n{}",
            record("u-z", "0.1.0"),
            record("u-a", "0.2.0"),
            record("u-b", "0.2.0")
        );
        let ids: Vec<String> = ordered(parse(&text))
            .iter()
            .map(|record| record.id().to_owned())
            .collect();
        assert_eq!(ids, ["u-z", "u-a", "u-b"]);
    }

    /// Файл, вшитый в бинарь, непуст и каждая его запись читается: число разделителей равно
    /// числу записей, а известная запись выпуска 1.1 находится по идентификатору.
    #[test]
    fn the_shipped_file_holds_readable_records() {
        let separators = SHIPPED
            .lines()
            .filter(|line| line.starts_with(SEPARATOR))
            .count();
        assert!(separators > 60, "{separators}");
        assert_eq!(shipped().len(), separators);
        let text = text_of("u-1-1-0-registry-one-include").expect("запись поставляется");
        assert!(text.contains("dacc_work::upgrade!("), "{text}");
        assert_eq!(text_of("u-9-9-9-nothing"), None);
    }
}
