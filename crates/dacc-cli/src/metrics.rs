//! `cargo dacc metrics` (решение 44, работа w-drift-index): счётчики пилота
//! одной командой — коммиты с основанием, записи журнала по видам, радиусы,
//! стадии работ и drift-индекс гипотезы H1 (решение 52). Метрики потока
//! (ADR-2026-066, работа w-flow-metrics) — модуль [`flow`]: коммиты на работу,
//! доля служебных коммитов, время цикла, захваты против ёмкости, динамика
//! известного долга и возраст заявок; в машинном формате они лежат в поле
//! `flow` исхода.

pub(crate) mod cycle;
mod debt;
mod flow;
mod history;
mod render;
mod stats;

use crate::code;
use crate::work::{finish, usage, words, Context, Refusal};
use dacc_journal::{Kind, Stage};
use std::ffi::OsString;

/// `cargo dacc metrics` — счётчики реестра и журнала одной командой.
pub(crate) fn run(args: &[OsString]) -> u8 {
    finish(words(args).and_then(|(words, _)| {
        if !words.is_empty() {
            return Err(usage(code::USAGE, "metrics"));
        }
        metrics()
    }))
}

/// Считает счётчики из реестра и журнала и печатает их построчно.
fn metrics() -> Result<u8, Refusal> {
    let context = Context::open_reading()?;
    let root = &context.repo.root;

    // Коммиты с основанием: трейлер Dacc-Work / Dacc-Slice в тексте коммита.
    // Считаются коммиты, а не строки трейлеров: коммит с двумя трейлерами
    // несёт одно основание (работа w-access-answers).
    let total = crate::git::read(root, &["rev-list", "--count", "HEAD"])
        .and_then(|out| out.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let with_basis = crate::git::read(root, &["log", "--format=%x1e%H%n%B"])
        .map(|log| basis_commits(&log))
        .unwrap_or(0);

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
    let landings = landings_by_executor(file_events.iter().chain(&dir_events));

    // Drift-индекс (гипотеза H1 решения 52): тот же счётчик, что и у команды
    // drift, — осиротевшие якоря, на которые не ссылается ни одна запись.
    let drift = crate::access::orphaned_anchors(root, &context.repo.config.doc).len();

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
    let flow = flow::collect(&context, &works, &file_events, total);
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
                .any(|line| line.starts_with("Dacc-Work:") || line.starts_with("Dacc-Slice:"))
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
