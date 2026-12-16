//! Уровни подсистем с исполнителем (ADR-2026-065, работа w-level-executor):
//! объявление `level!` сверяется с требованиями уровня, а не провозглашается.
//!
//! Требования — таблица [`REQUIREMENTS`]: уровень, идентификатор, описание и
//! функция проверки. Проверка отвечает [`Check::Met`] или
//! [`Check::Unmet`] с причиной; то, что инструмент проверить не умеет, не
//! проходит, а отказывает (так и заводится новая строка, пока работа не
//! построит проверку). Уровни кумулятивны: L3 включает требования L1 и L2. Таблицу читают два читателя — шаг калитки
//! `levels` и отчёт `conformance` — поэтому их вердикты не расходятся.
//!
//! Требования ниже названы в порядке уровней; строку заменяет работа,
//! которая строит проверку (строку L4 про независимость ревью заменила работа
//! w-land-independence, строку метрик потока — w-flow-metrics).

mod checks;

use crate::config::Config;
use crate::record::{field_value, record_fields};
use dacc_journal::Event;
use std::cell::OnceCell;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Уровень внедрения; L0 требований не имеет.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Level {
    L0,
    L1,
    L2,
    L3,
    L4,
}

impl Level {
    /// Уровни по возрастанию.
    pub(crate) const ALL: [Level; 5] = [Level::L0, Level::L1, Level::L2, Level::L3, Level::L4];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Level::L0 => "L0",
            Level::L1 => "L1",
            Level::L2 => "L2",
            Level::L3 => "L3",
            Level::L4 => "L4",
        }
    }

    /// Уровень по имени варианта: `L2` или `Level::L2`.
    pub(crate) fn parse(text: &str) -> Option<Level> {
        let name = text.rsplit("::").next().unwrap_or("").trim();
        Level::ALL.into_iter().find(|level| level.name() == name)
    }
}

/// Итог проверки одного требования.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Check {
    Met,
    /// Не выполнено; причина читается человеком и называет исправление.
    Unmet(String),
}

/// Что проверка знает о проекте: дерево, настройка и прочитанный один раз
/// журнал (его читают несколько требований).
pub(crate) struct Project<'a> {
    pub(crate) tree: &'a Path,
    pub(crate) config: &'a Config,
    journal: OnceCell<Result<Vec<Event>, String>>,
}

impl<'a> Project<'a> {
    pub(crate) fn new(tree: &'a Path, config: &'a Config) -> Project<'a> {
        Project {
            tree,
            config,
            journal: OnceCell::new(),
        }
    }

    /// События журнала дерева: одна запись и каталог вместе. Нет ни записи, ни
    /// каталога — пустой список; нечитаемое или нарушающее формат — ошибка.
    pub(crate) fn journal(&self) -> Result<&[Event], &str> {
        self.journal
            .get_or_init(|| read_journal(self.tree, self.config))
            .as_ref()
            .map(Vec::as_slice)
            .map_err(String::as_str)
    }
}

fn read_journal(tree: &Path, config: &Config) -> Result<Vec<Event>, String> {
    let file = tree.join(config.journal_file());
    let dir = tree.join(config.journal_dir());
    let mut events = Vec::new();
    let mut violations = Vec::new();
    let mut take = |read: std::io::Result<(Vec<Event>, Vec<dacc_journal::Violation>)>| {
        let (found, bad) = read.map_err(|error| format!("journal not read: {error}"))?;
        events.extend(found);
        violations.extend(bad);
        Ok::<(), String>(())
    };
    match dacc_journal::read_file(&file) {
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        read => take(read)?,
    }
    if dir.is_dir() {
        take(dacc_journal::read_dir(&dir))?;
    }
    match violations.first() {
        Some(first) => Err(format!(
            "the journal has {} unreadable event(s), the first: {first:?}",
            violations.len()
        )),
        None => Ok(events),
    }
}

/// Строка таблицы требований.
pub(crate) struct Requirement {
    pub(crate) level: Level,
    pub(crate) id: &'static str,
    /// Что требование значит — для отчёта `conformance`.
    pub(crate) what: &'static str,
    /// Проверка: проект и подсистема в нижнем регистре.
    pub(crate) check: fn(&Project, &str) -> Check,
}

/// Таблица требований по уровням (решение 65). Замена проверки — правка одной
/// строки.
pub(crate) const REQUIREMENTS: &[Requirement] = &[
    Requirement {
        level: Level::L1,
        id: "l1-components",
        what: "every workspace member has a component record and the subsystem owns one",
        check: checks::components_complete,
    },
    Requirement {
        level: Level::L1,
        id: "l1-taxonomy",
        what: "the subsystem is a value of the taxonomy",
        check: checks::taxonomy,
    },
    Requirement {
        level: Level::L2,
        id: "l2-gate",
        what: "the journal holds a recorded gate verdict",
        check: checks::gate_ran,
    },
    Requirement {
        level: Level::L2,
        id: "l2-journal",
        what: "the journal reads clean and holds a landed work",
        check: checks::journal,
    },
    Requirement {
        level: Level::L2,
        id: "l2-proofs",
        what: "a landed work carries an anti-vacuous proof",
        check: checks::proofs,
    },
    Requirement {
        level: Level::L3,
        id: "l3-debt-capacity",
        what: "debt_capacity is set in dacc.toml",
        check: checks::debt_capacity,
    },
    Requirement {
        level: Level::L3,
        id: "l3-intake-ttl",
        what:
            "the incoming flow is recorded: intake records exist and each has a readable due date",
        check: checks::intake_ttl,
    },
    Requirement {
        level: Level::L4,
        id: "l4-admission-profiles",
        what: "admission profiles are recorded",
        check: checks::admission_profiles,
    },
    Requirement {
        level: Level::L4,
        id: "l4-verification-capacity",
        what: "verification_capacity is set in dacc.toml",
        check: checks::verification_capacity,
    },
    Requirement {
        level: Level::L4,
        id: "l4-review-independence",
        what: "independence is possible and recorded: two distinct admission identities and a review! of a work by a recorded profile; work land enforces the radius's kind (work w-land-independence)",
        check: checks::review_independence,
    },
    Requirement {
        level: Level::L4,
        id: "l4-flow-metrics",
        what: "the journal feeds the flow metrics: a landing names its executor and a landed work has its start and landing in journal.toml",
        check: checks::flow_metrics,
    },
];

/// Результат одного требования для подсистемы.
pub(crate) struct Verdict {
    pub(crate) requirement: &'static Requirement,
    pub(crate) check: Check,
}

/// Все требования L1–L4 для подсистемы, в порядке таблицы.
pub(crate) fn evaluate(project: &Project, subsystem: &str) -> Vec<Verdict> {
    REQUIREMENTS
        .iter()
        .map(|requirement| Verdict {
            requirement,
            check: (requirement.check)(project, subsystem),
        })
        .collect()
}

/// Высший уровень, все требования которого (кумулятивно) выполнены.
pub(crate) fn verified(verdicts: &[Verdict]) -> Level {
    let mut reached = Level::L0;
    for level in Level::ALL.into_iter().skip(1) {
        let met = verdicts
            .iter()
            .filter(|v| v.requirement.level <= level)
            .all(|v| v.check == Check::Met);
        if !met {
            break;
        }
        reached = level;
    }
    reached
}

/// Объявление уровня: запись `level!`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Declared {
    pub(crate) id: String,
    /// Подсистема в нижнем регистре.
    pub(crate) subsystem: String,
    pub(crate) level: Level,
}

/// Значение варианта оси подсистем из `taxon!(Subsystem, Cli)`, нижний регистр.
pub(crate) fn subsystem_of(value: &str) -> Option<String> {
    let rest = value.split_once("taxon!(")?.1;
    let rest = rest.split_once("Subsystem")?.1.trim_start();
    let name = rest.strip_prefix(',')?.split(')').next()?.trim();
    (!name.is_empty()).then(|| name.to_lowercase())
}

/// Объявление из текста записи `id`; запись без читаемой подсистемы или
/// уровня — ошибка, а не молчаливый пропуск.
pub(crate) fn parse(id: &str, text: &str) -> Result<Declared, String> {
    let fields = record_fields(text);
    let subsystem = field_value(&fields, "subsystem")
        .and_then(subsystem_of)
        .ok_or_else(|| format!("{id}: no readable `subsystem: taxon!(Subsystem, …)`"))?;
    let level = field_value(&fields, "level")
        .and_then(Level::parse)
        .ok_or_else(|| format!("{id}: no readable `level: Level::L0..L4`"))?;
    Ok(Declared {
        id: id.to_owned(),
        subsystem,
        level,
    })
}

/// Объявления дерева по возрастанию имени файла; нет каталога — пусто.
pub(crate) fn read_all(tree: &Path, config: &Config) -> Result<Vec<Declared>, String> {
    let dir = tree.join(&config.doc).join("level");
    let listing = match fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let mut paths = Vec::new();
    for item in listing {
        paths.push(
            item.map_err(|error| format!("{}: {error}", dir.display()))?
                .path(),
        );
    }
    paths.sort();
    let mut out = Vec::new();
    for path in paths
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
    {
        let id = path
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let text =
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        out.push(parse(&id, &text)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = "dacc_work::level!(\"level-cli\",\n    // level: Level::L4\n    subsystem: taxon!(Subsystem, Cli),\n    level: Level::L2,\n);\n";

    #[test]
    fn a_declaration_is_read_by_field_not_by_text() {
        let declared = parse("level-cli", RECORD).expect("запись");
        assert_eq!(declared.subsystem, "cli");
        assert_eq!(declared.level, Level::L2);
        parse("x", "dacc_work::level!(\"x\", level: Level::L9,);").expect_err("уровень L9 принят");
        parse(
            "x",
            "dacc_work::level!(\"x\", subsystem: taxon!(Subsystem, Cli),);",
        )
        .expect_err("запись без уровня принята");
    }

    #[test]
    fn the_table_is_ordered_unique_and_has_every_level() {
        let levels: Vec<Level> = REQUIREMENTS.iter().map(|r| r.level).collect();
        assert!(levels.windows(2).all(|w| w[0] <= w[1]), "по уровням");
        let mut ids: Vec<&str> = REQUIREMENTS.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), REQUIREMENTS.len(), "идентификаторы различны");
        for level in &Level::ALL[1..] {
            assert!(levels.contains(level), "{} без требований", level.name());
        }
        assert!(REQUIREMENTS
            .iter()
            .all(|r| r.id.starts_with(&r.level.name().to_lowercase())));
    }

    fn verdicts(unmet: &[&str]) -> Vec<Verdict> {
        REQUIREMENTS
            .iter()
            .map(|requirement| Verdict {
                requirement,
                check: if unmet.contains(&requirement.id) {
                    Check::Unmet("x".into())
                } else {
                    Check::Met
                },
            })
            .collect()
    }

    #[test]
    fn levels_are_cumulative() {
        assert_eq!(verified(&verdicts(&[])), Level::L4);
        assert_eq!(verified(&verdicts(&["l4-flow-metrics"])), Level::L3);
        // Невыполненный L2 не пускает выше, даже когда L3 выполнен сам по себе.
        assert_eq!(verified(&verdicts(&["l2-proofs"])), Level::L1);
        assert_eq!(verified(&verdicts(&["l1-taxonomy"])), Level::L0);
    }
}
