//! Контекст команд работы: репозиторий со свёрткой журнала и записи плана.

use crate::code;
use crate::git;
use crate::record::{
    field_slug, field_value, flat, last_ident, obligation_ref, record_fields, slug_of,
    string_literal, variant_fields,
};
use crate::work::{refused, usage, Refusal};
use dacc_journal::{fold, Journal, Subject};
use std::fs;
use std::path::Path;

/// Репозиторий и свёртка журнала рабочего дерева.
pub struct Context {
    pub(crate) repo: git::Repo,
    pub(crate) journal: Journal,
}

impl Context {
    /// Открывает репозиторий и сворачивает журнал. Несворачиваемый журнал —
    /// отказ: новое событие поверх нарушения ничего не прояснит.
    pub fn open() -> Result<Context, Refusal> {
        let repo = git::Repo::discover(Path::new("."))
            .map_err(|problem| usage(problem.code, problem.reason))?;
        let file = repo.root.join(repo.config.journal_file());
        let dir = repo.root.join(repo.config.journal_dir());
        let (mut events, mut read_violations) =
            dacc_journal::read_file(&file).map_err(|error| {
                usage(
                    code::JOURNAL_NOT_READ,
                    format!("journal {} not read: {error}", file.display()),
                )
            })?;
        // Прежние файлы — замороженная история (решение 43); их может не быть у
        // нового проекта.
        if dir.is_dir() {
            let (dir_events, dir_violations) = dacc_journal::read_dir(&dir).map_err(|error| {
                usage(
                    code::JOURNAL_NOT_READ,
                    format!("journal {} not read: {error}", dir.display()),
                )
            })?;
            events.extend(dir_events);
            read_violations.extend(dir_violations);
        }
        let (journal, fold_violations) = fold(&events, &[], &[]);
        if let Some(violation) = read_violations.iter().chain(&fold_violations).next() {
            return Err(refused(
                code::JOURNAL_NOT_FOLD,
                format!(
                    "journal does not fold: {}: {}",
                    violation.file, violation.reason
                ),
            ));
        }
        Ok(Context { repo, journal })
    }

    /// Запись работы из плана.
    pub(crate) fn work(&self, id: &str) -> Result<Record, Refusal> {
        self.record(&self.repo.config.work_dir(), id)
    }

    /// Запись среза из плана.
    pub(crate) fn slice(&self, id: &str) -> Result<Record, Refusal> {
        self.record(&self.repo.config.slice_dir(), id)
    }

    /// Запись плана `<каталог>/<id>.rs`.
    fn record(&self, dir: &str, id: &str) -> Result<Record, Refusal> {
        let path = self.repo.root.join(dir).join(format!("{id}.rs"));
        fs::read_to_string(&path)
            .map(|text| Record::parse(&text))
            .map_err(|_| {
                refused(
                    code::WORK_NOT_IN_PLAN,
                    format!("{id} is not in the plan: no file {dir}/{id}.rs"),
                )
            })
    }

    /// Все работы плана по порядку номеров.
    pub(crate) fn works(&self) -> Result<Vec<(String, Record)>, Refusal> {
        let dir = self.repo.root.join(self.repo.config.work_dir());
        let entries = fs::read_dir(&dir).map_err(|error| {
            usage(
                code::PLAN_NOT_READ,
                format!("plan {} not read: {error}", dir.display()),
            )
        })?;
        let mut works = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(Subject::Work(number)) = name.strip_suffix(".rs").and_then(Subject::parse)
            else {
                continue;
            };
            let text = fs::read_to_string(entry.path()).unwrap_or_default();
            works.push((number, Record::parse(&text)));
        }
        works.sort_by_key(|(number, _)| number.clone());
        Ok(works)
    }
}

// Разбор записей реестра — в модуле `crate::record`: значениями полей, в
// одном месте на инструмент (работа w-access-split).

/// Происхождение — `WorkOrigin::Divergence` или `WorkOrigin::Defect`: имя
/// читается до первой фигурной скобки, чтобы текст нарушенного обещания не
/// менял вердикт.
fn origin_is_defect(value: &str) -> bool {
    let value = flat(value);
    let name = value.split('{').next().unwrap_or("").trim();
    name.ends_with("WorkOrigin::Divergence") || name.ends_with("WorkOrigin::Defect")
}

/// Ограничение, названное происхождением Divergence: `limitation: crate::limitation::l_x` — `l-x`.
/// Другое происхождение ограничения не называет.
fn divergence_limitation(origin: &str) -> Option<String> {
    let (name, fields) = variant_fields(origin);
    (name == "Divergence")
        .then(|| field_value(&fields, "limitation").and_then(slug_of))
        .flatten()
}

/// То, что команды читают из текста файла работы или среза.
pub(crate) struct Record {
    pub(crate) title: String,
    pub(crate) slice: Option<String>,
    pub(crate) area: Option<String>,
    pub(crate) radius: Option<String>,
    /// Происхождение Divergence или Defect — расхождение есть дефект: его
    /// починка без RedBefore не приземляется (решение 63: Defect не требует
    /// записи limitation!, но доказательство то же).
    pub(crate) defect: bool,
    /// Ограничение происхождения `WorkOrigin::Divergence { limitation: … }` — slug записи, которую
    /// объявляет работа. У Defect и прочих происхождений записи нет.
    pub(crate) limitation: Option<String>,
    /// Обязательство происхождения `WorkOrigin::Obligation` — slug записи,
    /// погашение которой приземляет эта работа (решение 35).
    pub(crate) obligation: Option<String>,
    /// Спецификация записи: `specification: crate::rfc::X`. У среза — это
    /// спецификация, чей контракт проверяется на закрытии.
    pub(crate) specification: Option<String>,
}

impl Record {
    pub(crate) fn parse(text: &str) -> Record {
        let fields = record_fields(text);
        Record {
            title: field_value(&fields, "title")
                .and_then(string_literal)
                .unwrap_or_default(),
            slice: field_slug(text, "slice"),
            area: field_value(&fields, "taxon").map(|value| {
                value
                    .rsplit_once(',')
                    .map_or(value, |(_, name)| name)
                    .trim()
                    .trim_end_matches(')')
                    .trim()
                    .to_lowercase()
            }),
            radius: field_value(&fields, "radius")
                .and_then(last_ident)
                .map(|radius| radius.to_lowercase()),
            defect: field_value(&fields, "origin").is_some_and(origin_is_defect),
            limitation: field_value(&fields, "origin").and_then(divergence_limitation),
            obligation: field_value(&fields, "origin").and_then(obligation_ref),
            specification: field_value(&fields, "specification").and_then(last_ident),
        }
    }

    /// Область темы коммита — подсистема работы.
    pub(crate) fn area(&self, id: &str) -> Result<&str, Refusal> {
        self.area.as_deref().ok_or_else(|| {
            refused(
                code::SUBSYSTEM_NOT_READ,
                format!("the subsystem taxon!(Subsystem, …) of {id} cannot be read"),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Радиус читается из текста работы: `radius: BlastRadius::Xxx`.
    #[test]
    fn record_parses_radius() {
        let crate_radius =
            Record::parse("dacc_work::work!(\"w-x\",\n    radius: BlastRadius::Crate,\n);");
        assert_eq!(crate_radius.radius.as_deref(), Some("crate"));
        let local = Record::parse("dacc_work::work!(\"w-x\",\n    radius: BlastRadius::Local,\n);");
        assert_eq!(local.radius.as_deref(), Some("local"));
    }

    /// Происхождение Divergence читается из текста работы: по нему приземление
    /// требует RedBefore — вида доказательства «тест падал до починки».
    #[test]
    fn record_parses_divergence() {
        let defect = Record::parse(
            "dacc_work::work!(\"w-x\",\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_002, limitation: crate::limitation::l_x },\n);",
        );
        assert!(defect.defect);
        assert_eq!(defect.limitation.as_deref(), Some("l-x"));
        let plain = Record::parse("dacc_work::work!(\"w-x\",\n    radius: BlastRadius::Local,\n);");
        assert!(!plain.defect);
    }

    /// Происхождение Defect даёт тот же признак, а слово «Defect» в тексте
    /// чужого происхождения его не даёт.
    #[test]
    fn record_parses_defect() {
        let defect = Record::parse(
            "dacc_work::work!(\"w-x\",\n    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new(\"x\") },\n);",
        );
        assert!(defect.defect);
        assert_eq!(defect.limitation, None);
        let toil = Record::parse(
            "dacc_work::work!(\"w-x\",\n    origin: WorkOrigin::Toil { justification: NonEmptyStr::new(\"Defect Divergence\") },\n);",
        );
        assert!(!toil.defect);
    }
}
