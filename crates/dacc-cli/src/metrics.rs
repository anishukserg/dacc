//! `cargo dacc metrics` (решение 44, работа w-drift-index): счётчики пилота
//! одной командой — коммиты с основанием, записи журнала по видам, радиусы,
//! стадии работ и drift-индекс гипотезы H1 (решение 52). Метрики потока
//! (ADR-2026-066, работа w-flow-metrics) — модуль [`flow`]: коммиты на работу,
//! доля служебных коммитов, время цикла, захваты против ёмкости, динамика
//! известного долга и возраст заявок; в машинном формате они лежат в поле
//! `flow` исхода. Окно `--since <ревизия|ГГГГ-ММ-ДД>` (работа
//! w-metrics-window) — модуль [`window`]: оно сужает коммиты на работу, долю
//! служебных коммитов, время цикла и приземления по исполнителям; остальное
//! читается как прежде, и ответ называет окно первой строкой.

pub(crate) mod cycle;
mod debt;
mod flow;
pub(crate) mod history;
mod render;
mod stats;
mod window;

use crate::code;
use crate::message_rules::{SLICE_TRAILER, WORK_TRAILER};
use crate::work::{finish, usage, words, Context, Refusal};
use dacc_journal::{Kind, Stage};
use std::ffi::OsString;
use window::Window;

/// `cargo dacc metrics [--since <ревизия|ГГГГ-ММ-ДД>]` — счётчики реестра и
/// журнала одной командой.
pub(crate) fn run(args: &[OsString]) -> u8 {
    finish(words(args).and_then(|(words, _)| {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        match words.as_slice() {
            [] => metrics(None),
            ["--since", since] => metrics(Some(since)),
            ["--since"] => Err(usage(
                code::FLAG_NEEDS_VALUE,
                "--since needs a revision or a YYYY-MM-DD date",
            )),
            _ => Err(usage(code::USAGE, "metrics")),
        }
    }))
}

/// Считает счётчики из реестра и журнала и печатает их построчно; `since` —
/// значение `--since`.
fn metrics(since: Option<&str>) -> Result<u8, Refusal> {
    let context = Context::open_reading()?;
    let root = &context.repo.root;

    // Коммиты с основанием: трейлер Dacc-Work / Dacc-Slice в тексте коммита.
    // Считаются коммиты, а не строки трейлеров: коммит с двумя трейлерами
    // несёт одно основание (работа w-access-answers).
    let total = crate::git::read(root, &["rev-list", "--count", "HEAD"])
        .and_then(|out| out.trim().parse::<usize>().ok())
        .unwrap_or(0);
    // Окно названо до первой строки вывода: негодное значение не печатает
    // ничего, кроме отказа.
    let window = Window::open(root, since, total)?;
    let with_basis = crate::git::read(root, &["log", "--format=%x1e%H%n%B"])
        .map_or(0, |log| basis_commits(&log));

    // Стадии работ и радиусы из плана.
    let works = context.works()?;
    let mut stages = [0usize; 5];
    let mut radii = std::collections::BTreeMap::<String, usize>::new();
    for (number, work) in &works {
        stages[stage_index(context.journal.stage(number))] += 1;
        if let Some(radius) = &work.radius {
            *radii.entry(radius.clone()).or_default() += 1;
        }
    }

    // Записи журнала по видам: одна запись и прежние файлы-события.
    let file = root.join(context.repo.config.journal_file());
    let dir = root.join(context.repo.config.journal_dir());
    let (file_events, _) =
        dacc_journal::read_file(&file).unwrap_or_else(|_| (Vec::new(), Vec::new()));
    let (dir_events, _) = if dir.is_dir() {
        dacc_journal::read_dir(&dir).unwrap_or_else(|_| (Vec::new(), Vec::new()))
    } else {
        (Vec::new(), Vec::new())
    };
    let mut kinds = [0usize; 6];
    for event in file_events.iter().chain(&dir_events) {
        kinds[kind_index(&event.kind)] += 1;
    }
    // Приземления окна: запись `journal.toml` — по коммиту, внёсшему её;
    // прежний файл к коммиту не привязан и в ограниченное окно не входит.
    let places = history::journal_places(root, &context.repo.config.journal_file());
    let commit_of = |event: &dacc_journal::Event| {
        let place = dacc_journal::entry_number(&event.file).and_then(|at| places.get(at));
        place.map(|place| place.commit.as_str())
    };
    let landings = landings_by_executor(
        file_events
            .iter()
            .filter(|event| window.has(commit_of(event)))
            .chain(dir_events.iter().filter(|_| window.has(None))),
    );

    // Drift-индекс (гипотеза H1 решения 52): тот же счётчик, что и у команды
    // drift, — осиротевшие якоря, на которые не ссылается ни одна запись.
    let drift = crate::access::orphaned_anchors(root, &context.repo.config.doc).len();

    for line in window.text() {
        println!("{line}");
    }
    println!("commits: {total} total, {with_basis} with basis");
    println!(
        "work states: {} planned, {} started, {} landed, {} from history, {} abandoned",
        stages[0], stages[1], stages[2], stages[3], stages[4]
    );
    let radii_text = if radii.is_empty() {
        "none".to_owned()
    } else {
        radii
            .iter()
            .map(|(radius, count)| format!("{radius} {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    println!("radii: {radii_text}");
    println!(
        "journal: {} started, {} gate, {} landed, {} abandoned, {} closed, {} void",
        kinds[0], kinds[1], kinds[2], kinds[3], kinds[4], kinds[5]
    );
    println!("landings by executor: {}", landings.text());
    println!("drift: {drift} orphaned anchors");

    // Метрики потока: из журнала и git, без часов машины.
    let flow = flow::collect(&context, &works, &file_events, &places, window);
    for line in flow.text() {
        println!("{line}");
    }
    crate::outcome::data("landings_by_executor", landings.json());
    crate::outcome::data("flow", flow.json());
    Ok(0)
}

/// Приземления по исполнителям (w-landing-executor, тезис 4 DACC.md): события
/// landed, сгруппированные по профилю. Прежние события профиля не называют, их
/// число — отдельная строка, а не выдуманный исполнитель.
#[derive(Debug, Default, PartialEq, Eq)]
struct Landings {
    named: std::collections::BTreeMap<String, usize>,
    unnamed: usize,
}

fn landings_by_executor<'a>(events: impl Iterator<Item = &'a dacc_journal::Event>) -> Landings {
    let mut landings = Landings::default();
    for event in events {
        if let Kind::Landed { executor, .. } = &event.kind {
            match executor {
                Some(profile) => *landings.named.entry(profile.clone()).or_default() += 1,
                None => landings.unnamed += 1,
            }
        }
    }
    landings
}

impl Landings {
    /// Строка для людей: `a-x 2, unnamed 5`; нет приземлений — `none`.
    fn text(&self) -> String {
        let mut parts: Vec<String> = self
            .named
            .iter()
            .map(|(profile, count)| format!("{profile} {count}"))
            .collect();
        if self.unnamed > 0 {
            parts.push(format!("unnamed {}", self.unnamed));
        }
        if parts.is_empty() {
            "none".to_owned()
        } else {
            parts.join(", ")
        }
    }

    /// Объект `{"executors":{"a-x":2},"unnamed":5}`.
    fn json(&self) -> String {
        let named: Vec<String> = self
            .named
            .iter()
            .map(|(profile, count)| format!("{}:{count}", crate::format::string(profile)))
            .collect();
        format!(
            "{{\"executors\":{{{}}},\"unnamed\":{}}}",
            named.join(","),
            self.unnamed
        )
    }
}

/// Число коммитов, несущих основание: запись с трейлером Dacc-Work или
/// Dacc-Slice. Коммит с двумя трейлерами считается один раз.
fn basis_commits(log: &str) -> usize {
    log.split('\x1e')
        .filter(|record| {
            record
                .lines()
                .any(|line| line.starts_with(WORK_TRAILER) || line.starts_with(SLICE_TRAILER))
        })
        .count()
}

/// Индекс стадии в счётчике работ: planned, started, landed, from history,
/// abandoned. Текст стадии в work использует тот же порядок.
pub(crate) fn stage_index(stage: Stage) -> usize {
    match stage {
        Stage::Planned => 0,
        Stage::Started => 1,
        Stage::Landed => 2,
        Stage::LandedFromHistory => 3,
        Stage::Abandoned => 4,
    }
}

/// Индекс вида в счётчике журнала: started, gate, landed, abandoned, closed, void.
fn kind_index(kind: &Kind) -> usize {
    match kind {
        Kind::Started { .. } => 0,
        Kind::Gate { .. } => 1,
        Kind::Landed { .. } => 2,
        Kind::Abandoned { .. } => 3,
        Kind::Closed => 4,
        Kind::Void { .. } => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Индексы стадий и видов ложатся на счётчики `metrics`.
    #[test]
    fn stage_and_kind_indexes() {
        assert_eq!(stage_index(Stage::Planned), 0);
        assert_eq!(stage_index(Stage::Started), 1);
        assert_eq!(stage_index(Stage::Landed), 2);
        assert_eq!(stage_index(Stage::LandedFromHistory), 3);
        assert_eq!(stage_index(Stage::Abandoned), 4);
        assert_eq!(kind_index(&Kind::Started { executor: None }), 0);
        assert_eq!(kind_index(&Kind::Closed), 4);
    }

    /// Метрика считает коммиты с основанием, а не строки трейлеров: коммит с
    /// двумя трейлерами несёт одно основание (работа w-access-answers).
    #[test]
    fn metrics_counts_commits_not_trailers() {
        let log = concat!(
            "\u{1e}abc\n[FEAT](cli): x\n\nDacc-Work: w-001\nDacc-Slice: s-001\n",
            "\u{1e}def\n[FEAT](cli): y\n\nDacc-Work: w-002\n",
            "\u{1e}ghi\n[FEAT](cli): z\n"
        );
        assert_eq!(basis_commits(log), 2);
    }

    /// Приземления считаются по исполнителям; прежние события без профиля
    /// идут отдельным числом.
    #[test]
    fn landings_are_counted_per_executor() {
        let landed = |executor: Option<&str>| {
            dacc_journal::Event::new(
                dacc_journal::Subject::Work("w-1".to_owned()),
                "2026-09-11T03:15:00Z".to_owned(),
                Kind::Landed {
                    commit: "a".repeat(40),
                    tree: "a".repeat(40),
                    evidence: dacc_journal::Evidence::Gate,
                    proofs: Vec::new(),
                    executor: executor.map(str::to_owned),
                },
            )
        };
        let events = [landed(Some("a-x")), landed(Some("a-x")), landed(None)];
        let landings = landings_by_executor(events.iter());
        assert_eq!(landings.text(), "a-x 2, unnamed 1");
        assert_eq!(landings.json(), "{\"executors\":{\"a-x\":2},\"unnamed\":1}");
        assert_eq!(landings_by_executor([].iter()).text(), "none");
    }
}
