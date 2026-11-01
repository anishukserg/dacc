//! Живые шаблоны правила (работа w-scope-glob-empty): сколько файлов члена выбирает каждый элемент
//! области и каждый тестовый путь правила.
//!
//! Правило с областью `["src/**", "src/ghost/**"]` сканирует файлы, пока выбирает хоть один из
//! шаблонов, и общая проверка «область пуста» молчит, а второй шаблон давно мёртв: каталог
//! переименован, закреплённый файл пропал, опечатка. Прежний скрипт пилота AngaraBase отказывал
//! именно на пропавшем закреплённом файле, поэтому тут считается каждый шаблон отдельно. Счёт по
//! одному члену ничего не решает — шаблон законно мёртв в члене, у которого нет нужного
//! каталога, — приговор выносит калитка по сумме членов.
//!
//! Три вида элементов, ключ счёта — вид и шаблон, как он записан в правиле:
//!
//! - `scope:<шаблон>` — включающий шаблон: сколько файлов из тех, что правило в самом деле
//!   сканирует (область, за вычетом исключений и, при `production_only`, тестовых), он выбирает;
//! - `scope:!<шаблон>` — исключение: сколько файлов крейта выбирают включающие шаблоны области и
//!   исключение их убирает; другие исключения в счёт не входят, поэтому вложенное исключение рядом
//!   с широким живо; исключение, которое ничего не убирает, ничего не значит;
//! - `tests:<шаблон>` — тестовый путь: сколько файлов крейта он называет тестовыми.
//!
//! В члене, где правило не действует (`members`), все счётчики нули.

use crate::glob::Glob;
use std::collections::BTreeMap;

/// Сколько файлов выбирает каждый элемент области `scope` и каждый тестовый путь `tests` правила в
/// одном члене. `paths` — все файлы члена, `scanned` — те, что правило сканирует, `applies` — что
/// правило в этом члене действует. Не разбираемый шаблон в счёт не входит: его негодность называет
/// разбор правила, а не этот счёт.
pub(crate) fn pattern_files(
    scope: &[&str],
    tests: &[String],
    paths: &[&str],
    scanned: &[&str],
    applies: bool,
) -> BTreeMap<String, usize> {
    let count =
        |glob: &Glob, among: &[&str]| among.iter().filter(|path| glob.matches(path)).count();
    let includes: Vec<Glob> = scope
        .iter()
        .filter(|text| !text.starts_with('!'))
        .filter_map(|text| Glob::parse(text).ok())
        .collect();
    let mut out = BTreeMap::new();
    for text in scope {
        let live = match text.strip_prefix('!') {
            // Исключение пробуется на файлах, которые область выбрала бы без него: рукой по
            // шаблонам, а не по `scanned`, где исключённого файла уже нет.
            Some(rest) => Glob::parse(rest).ok().map(|glob| {
                paths
                    .iter()
                    .filter(|path| glob.matches(path) && includes.iter().any(|i| i.matches(path)))
                    .count()
            }),
            None => Glob::parse(text).ok().map(|glob| count(&glob, scanned)),
        };
        if let Some(live) = live {
            out.insert(format!("scope:{text}"), if applies { live } else { 0 });
        }
    }
    for text in tests {
        if let Ok(glob) = Glob::parse(text) {
            out.insert(
                format!("tests:{text}"),
                if applies { count(&glob, paths) } else { 0 },
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATHS: [&str; 4] = [
        "src/lib.rs",
        "src/query/exec.rs",
        "src/gen/out.rs",
        "tests/it.rs",
    ];

    #[test]
    fn an_include_counts_the_files_the_rule_scans_not_the_files_it_matches() {
        // `src/gen/**` называет файл, но исключение его убрало: правило его не сканирует.
        let scanned = ["src/lib.rs", "src/query/exec.rs"];
        let counts = pattern_files(
            &["src/**", "src/gen/**", "!src/gen/**", "src/ghost/**"],
            &[],
            &PATHS,
            &scanned,
            true,
        );
        assert_eq!(counts["scope:src/**"], 2);
        assert_eq!(counts["scope:src/gen/**"], 0);
        assert_eq!(counts["scope:src/ghost/**"], 0);
    }

    #[test]
    fn an_exclusion_counts_the_files_it_removes_from_the_scope() {
        let scanned = ["src/lib.rs", "src/query/exec.rs"];
        let counts = pattern_files(
            &["src/**", "!src/gen/**", "!src/ghost/**", "!tests/**"],
            &[],
            &PATHS,
            &scanned,
            true,
        );
        assert_eq!(counts["scope:!src/gen/**"], 1);
        assert_eq!(counts["scope:!src/ghost/**"], 0);
        // `tests/it.rs` область и не выбирала, исключать нечего.
        assert_eq!(counts["scope:!tests/**"], 0);
    }

    #[test]
    fn a_test_path_counts_the_files_it_names() {
        let tests = ["tests_*.rs".to_owned(), "tests/**".to_owned()];
        let counts = pattern_files(&[], &tests, &PATHS, &[], true);
        assert_eq!(counts["tests:tests_*.rs"], 0);
        assert_eq!(counts["tests:tests/**"], 1);
    }

    #[test]
    fn a_member_the_rule_does_not_reach_counts_zero_everywhere() {
        let tests = ["tests/**".to_owned()];
        let counts = pattern_files(&["src/**", "!src/gen/**"], &tests, &PATHS, &PATHS, false);
        assert!(counts.values().all(|n| *n == 0), "{counts:?}");
        assert_eq!(counts.len(), 3);
    }
}
