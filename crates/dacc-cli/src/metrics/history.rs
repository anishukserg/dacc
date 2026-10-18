//! История git для метрик потока: служебные коммиты, коммиты на работу и
//! даты, с которыми в историю вошли записи журнала. Читаются только объекты
//! git — коммиты, их даты коммитера и содержимое файла журнала в них; часы
//! машины в числа не входят.

use crate::config::Config;
use crate::git;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::Stdio;

/// Коммиты истории HEAD в разрезе метрик потока.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Commits {
    /// Служебные коммиты (определение — [`is_service`]).
    pub(super) service: usize,
    /// Коммиты с трейлером `Dacc-Work: <работа>` по работам; коммит с двумя
    /// трейлерами одной работы считается один раз.
    pub(super) by_work: BTreeMap<String, usize>,
}

/// Служебный путь: файл, который меняет ритуал, а не содержание.
///
/// Служебны (`doc` — корень реестра из настройки):
///
/// - файл журнала `<doc>/journal.toml` и всё под прежним каталогом журнала
///   `<doc>/journal/`;
/// - записи плана — файлы `.rs` прямо в `<doc>/work/`, `<doc>/slice/` и
///   `<doc>/thrust/`: единицы работы, срезы и направления;
/// - замер трения `<doc>/work-new.tsv`, который `work new` дописывает рядом с
///   записью работы.
///
/// Остальное — содержание: код, тесты, решения, правила, заявки, порождённые
/// файлы.
fn is_service(path: &str, config: &Config) -> bool {
    let under = |dir: &str| {
        path.strip_prefix(dir)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    if path == config.journal_file()
        || path == format!("{}/work-new.tsv", config.doc)
        || under(&config.journal_dir()).is_some()
    {
        return true;
    }
    let plan = [
        config.work_dir(),
        config.slice_dir(),
        format!("{}/thrust", config.doc),
    ];
    plan.iter()
        .any(|dir| under(dir).is_some_and(|name| name.ends_with(".rs") && !name.contains('/')))
}

/// Разбирает `git log --format=%x1e%H%x1f%B%x1f --name-only`: запись коммита
/// — хэш, сообщение, затем пустая строка и пути.
///
/// Служебный коммит меняет хотя бы один путь, и каждый его путь служебный
/// ([`is_service`]). Коммит без путей — слияние без собственного диффа или
/// пустой коммит — служебным не считается: он не менял журнал и записи плана.
fn parse_log(log: &str, config: &Config) -> Commits {
    let mut commits = Commits::default();
    for record in log.split('\x1e').filter(|record| !record.trim().is_empty()) {
        let mut parts = record.splitn(3, '\x1f');
        let (Some(_hash), Some(message), Some(files)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let works: BTreeSet<&str> = message
            .lines()
            .filter_map(|line| line.strip_prefix("Dacc-Work:"))
            .map(str::trim)
            .filter(|work| !work.is_empty())
            .collect();
        for work in works {
            *commits.by_work.entry(work.to_owned()).or_default() += 1;
        }
        let paths: Vec<&str> = files.lines().filter(|line| !line.is_empty()).collect();
        if !paths.is_empty() && paths.iter().all(|path| is_service(path, config)) {
            commits.service += 1;
        }
    }
    commits
}

/// Коммиты истории HEAD. Историю, которую git не отдал (нет коммитов),
/// читает пустой ответ: все счётчики нули.
pub(super) fn commits(root: &Path, config: &Config) -> Commits {
    // Переименования разложены на удаление и создание: иначе перенос файла
    // содержания в служебный путь показал бы только новый путь.
    let args = [
        "-c",
        "core.quotepath=off",
        "log",
        "--no-renames",
        "--format=%x1e%H%x1f%B%x1f",
        "--name-only",
    ];
    git::read(root, &args).map_or_else(Commits::default, |log| parse_log(&log, config))
}

/// Число записей в тексте `journal.toml`: заголовки `[[events]]`.
fn count_entries(text: &str) -> usize {
    text.lines()
        .filter(|line| line.trim_end() == "[[events]]")
        .count()
}

/// Число записей объекта `spec` (`<коммит>:<путь>`), которое отдаёт
/// `git cat-file --batch`; объекта нет — 0. `None` — ответ не прочитан.
fn count_one(input: &mut impl Write, output: &mut impl BufRead, spec: &str) -> Option<usize> {
    // Запрос и ответ идут по одному: ни один канал не успевает заполниться.
    writeln!(input, "{spec}").ok()?;
    let mut header = String::new();
    output.read_line(&mut header).ok()?;
    match header.split_whitespace().collect::<Vec<_>>().as_slice() {
        [_, "blob", size] => {
            // Содержимое и завершающий перевод строки.
            let mut body = vec![0u8; size.parse::<usize>().ok()? + 1];
            output.read_exact(&mut body).ok()?;
            Some(count_entries(&String::from_utf8_lossy(&body)))
        }
        [_, "missing"] => Some(0),
        _ => None,
    }
}

/// Число записей файла `file` в каждом из коммитов `commits`, по порядку;
/// коммит, где файла нет, — 0. `None` — git не ответил.
fn entry_counts(root: &Path, file: &str, commits: &[(String, i64)]) -> Option<Vec<usize>> {
    let mut child = git::command(root)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = child.stdin.take()?;
    let mut output = BufReader::new(child.stdout.take()?);
    let counts = commits
        .iter()
        .map(|(sha, _)| count_one(&mut input, &mut output, &format!("{sha}:{file}")))
        .collect();
    drop(input);
    let _ = child.wait();
    counts
}

/// Время коммита, с которым запись журнала вошла в историю HEAD: для записи
/// номер `N` — `times[N]`, секунды Unix.
///
/// Коммиты, менявшие файл журнала, идут от старых к новым (топологический
/// порядок). Запись номер `N` вошла с первым коммитом, чей файл журнала имеет
/// больше `N` записей. Журнал только дописывается, поэтому число записей не
/// убывает; для слияний, где оно прыгает, это приближение — запись получает
/// дату первого коммита, показавшего её номер. Дата коммитера задаётся при
/// коммите и может идти назад (перебазирование, часы разных машин), поэтому
/// время берётся как бегущий максимум: цикл не бывает отрицательным. Записи,
/// которых нет ни в одном коммите (рабочее дерево), в списке нет.
pub(super) fn journal_times(root: &Path, file: &str) -> Vec<i64> {
    let args = [
        "log",
        "--topo-order",
        "--reverse",
        "--format=%H %ct",
        "--",
        file,
    ];
    let listing = git::read(root, &args).unwrap_or_default();
    let commits: Vec<(String, i64)> = listing
        .lines()
        .filter_map(|line| {
            let (sha, date) = line.split_once(' ')?;
            Some((sha.to_owned(), date.parse().ok()?))
        })
        .collect();
    let Some(counts) = entry_counts(root, file, &commits) else {
        return Vec::new();
    };
    let dates: Vec<i64> = commits.iter().map(|(_, date)| *date).collect();
    positions(&dates, &counts)
}

/// Время каждой позиции по датам коммитов и числам записей в них (оба списка —
/// от старых коммитов к новым): позиция получает бегущий максимум дат до
/// первого коммита, чей журнал её содержит. Убывание числа записей (файл
/// переписан) новых позиций не создаёт.
fn positions(dates: &[i64], counts: &[usize]) -> Vec<i64> {
    let mut times = Vec::new();
    let mut latest = i64::MIN;
    for (&date, &count) in dates.iter().zip(counts) {
        latest = latest.max(date);
        while times.len() < count {
            times.push(latest);
        }
    }
    times
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Служебны журнал, прежний каталог журнала, записи плана и замер трения;
    /// содержание, правила, заявки и вложенные каталоги — нет.
    #[test]
    fn service_paths_are_the_journal_and_the_plan_records() {
        let config = Config::default();
        for path in [
            "doc/journal.toml",
            "doc/journal/2026-09-11T03-15-00Z-w-1-started.toml",
            "doc/work/w-1.rs",
            "doc/slice/s-1.rs",
            "doc/thrust/t-1.rs",
            "doc/work-new.tsv",
        ] {
            assert!(is_service(path, &config), "{path}");
        }
        for path in [
            "crates/dacc-cli/src/lib.rs",
            "doc/adr/adr-1.rs",
            "doc/rule/r-1.rs",
            "doc/intake/i-1.rs",
            "doc/work/README.md",
            "doc/work/nested/w-1.rs",
            "doc/journalist.toml",
            "doc/workshop/w-1.rs",
            "journal.toml",
            "site/doc/work/w-1.rs",
        ] {
            assert!(!is_service(path, &config), "{path}");
        }
    }

    /// Коммит служебный, если все его пути служебные; хотя бы один путь
    /// содержания, пустой список путей (слияние) и чужой трейлер этого не
    /// меняют; трейлеры считаются коммитами, не строками.
    #[test]
    fn a_commit_is_service_only_when_every_path_is() {
        let log = concat!(
            "\u{1e}aaa\u{1f}[PLAN](cli): started\n\nDacc-Work: w-1\n\u{1f}\n\ndoc/journal.toml\n",
            "\u{1e}bbb\u{1f}[FEAT](cli): x\n\nDacc-Work: w-1\nDacc-Work: w-1\nDacc-Slice: s-1\n\u{1f}\n\ndoc/journal.toml\nsrc/lib.rs\n",
            "\u{1e}ccc\u{1f}Merge\n\nDacc-Work: w-2\n\u{1f}\n",
            "\u{1e}ddd\u{1f}[PLAN](work): plan\n\u{1f}\n\ndoc/work/w-3.rs\ndoc/slice/s-1.rs\n",
        );
        let commits = parse_log(log, &Config::default());
        assert_eq!(commits.service, 2);
        assert_eq!(
            commits.by_work,
            BTreeMap::from([("w-1".to_owned(), 2), ("w-2".to_owned(), 1)])
        );
    }

    /// Позиция берёт дату первого коммита, чей журнал её содержит; прыжок
    /// числа записей (слияние) отдаёт новые позиции одной дате; дата,
    /// пошедшая назад, и убывание числа записей циклов не обращают вспять.
    #[test]
    fn positions_take_the_running_maximum_of_commit_dates() {
        assert_eq!(
            positions(&[100, 200, 300], &[1, 1, 4]),
            [100, 300, 300, 300]
        );
        // Дата коммитера пошла назад (перебазирование): позиция не раньше предыдущей.
        assert_eq!(positions(&[500, 100, 200], &[1, 2, 3]), [500, 500, 500]);
        // Файл переписан короче: новых позиций нет, старые остаются.
        assert_eq!(positions(&[10, 20, 30], &[3, 1, 3]), [10, 10, 10]);
        assert!(positions(&[], &[]).is_empty());
    }

    #[test]
    fn entries_are_counted_by_their_headers() {
        let text = "[[events]]\nevent = \"started\"\n[[events]]\nevent = \"gate\"\nnote = \"[[events]]\"\n";
        assert_eq!(count_entries(text), 2);
        assert_eq!(count_entries(""), 0);
    }
}
