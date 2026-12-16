//! Шаг калитки «срок заявки» (решение 65, работа w-intake-ttl): открытая
//! заявка `intake!` с истёкшим сроком — отказ калитки `intake-expired`.
//!
//! Срок судится по дате проверяемого коммита, поэтому вердикт детерминирован:
//! заявка со сроком `due` истекла, когда `due` раньше этого дня; в день срока
//! она ещё в силе. «Сегодня» — дата коммитера коммита, записанная в его
//! объекте (см. [`date`]), а не часы машины. Автор коммита задаёт дату сам,
//! поэтому «сегодня» — бо́льшая из дат коммита и его первого родителя
//! ([`date::judged_day`]): коммит не отодвигает часы за родителя, которого
//! судили по его собственной дате, и истёкшую заявку не воскресить задним
//! числом. У корня и в мелком клоне без родителя день — дата самого коммита.
//! Какой это коммит:
//!
//! - `work done` и `work land` передают калитке `--at <коммит>` — сам
//!   кандидат, чьё дерево проверяется;
//! - без `--at` — опора калитки (`--base`, по умолчанию HEAD): хук pre-commit
//!   проверяет индекс ещё не созданного коммита, у которого даты нет, и судит
//!   по HEAD; созданный коммит затем судит та же калитка на нём самом.
//!
//! Открыта только заявка с исходом `Open`. Остальные исходы закрывают заявку и
//! срока не имеют: `BecameWork`, `DecidedBy`, `Rejected` и исходы решения 69 —
//! `Answered` (отвечена записью знания) и `Noted` (наблюдение принято к
//! сведению). Срок остаётся обязательным у всех видов, но судится только у
//! открытой: закрывают заявку честным исходом, а не забвением.
//!
//! Нет каталога записей — у шага нет предмета, он называется невыполненным.
//! Нет даты (корневой коммит без HEAD, ревизия не коммит) — тоже. Запись,
//! которую не разобрать, — отказ: молчаливый пропуск открыл бы обход.
//!
//! Записи читает тот же разбор полей, что у остальных шагов ([`crate::record`]);
//! `status` и ручка ослабления продления срока берут этот же разбор.

pub(crate) mod date;

use super::{fail, Fail, Gate};
use crate::code;
use crate::config::Config;
use crate::record::{field_value, record_fields};
use date::{judged_day, Day};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// За сколько дней до срока `status` называет открытую заявку.
pub(crate) const NEAR_DAYS: i64 = 7;

/// Заявка, как её видят срок, ручка продления и метрики потока.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Intake {
    /// Slug по имени файла записи.
    pub(crate) id: String,
    pub(crate) due: Day,
    /// День открытия (`opened: date!(г, м, д)`). Шаг срока его не судит, и
    /// запись без читаемой даты открытия остаётся читаемой: `None` называет
    /// возраст заявки неизвестным, а не отказывает.
    pub(crate) opened: Option<Day>,
    /// Исход — `Open`.
    pub(crate) open: bool,
}

/// Положение открытой заявки относительно срока на день `today`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// Срок прошёл столько дней назад.
    Expired(i64),
    /// Срок через столько дней (0 — сегодня), не больше [`NEAR_DAYS`].
    Near(i64),
    /// Решена или срок далеко.
    Quiet,
}

impl Intake {
    /// Сколько дней заявке на день `today`: от дня открытия; открытая «в
    /// будущем» заявка — 0, а не отрицательный возраст. Нет даты открытия —
    /// `None`.
    pub(crate) fn age_days(&self, today: Day) -> Option<i64> {
        self.opened.map(|opened| opened.days_until(today).max(0))
    }

    pub(crate) fn standing(&self, today: Day) -> Standing {
        if !self.open {
            return Standing::Quiet;
        }
        match today.days_until(self.due) {
            left if left < 0 => Standing::Expired(-left),
            left if left <= NEAR_DAYS => Standing::Near(left),
            _ => Standing::Quiet,
        }
    }
}

/// Заявка из текста записи `id`. Срок читается из `due: date!(г, м, д)`,
/// исход — по имени варианта `IntakeOutcome`.
pub(crate) fn parse(id: &str, text: &str) -> Result<Intake, String> {
    let fields = record_fields(text);
    let due = field_value(&fields, "due")
        .and_then(Day::from_macro)
        .ok_or_else(|| format!("{id}: no readable `due: date!(year, month, day)`"))?;
    let outcome =
        field_value(&fields, "outcome").ok_or_else(|| format!("{id}: no `outcome` field"))?;
    let head = outcome.split(['(', '{']).next().unwrap_or("");
    let variant = head.rsplit("::").next().unwrap_or("").trim();
    let open = match variant {
        "Open" => true,
        "BecameWork" | "DecidedBy" | "Answered" | "Noted" | "Rejected" => false,
        other => return Err(format!("{id}: unknown intake outcome `{other}`")),
    };
    Ok(Intake {
        id: id.to_owned(),
        due,
        opened: field_value(&fields, "opened").and_then(Day::from_macro),
        open,
    })
}

/// Заявки дерева по возрастанию имени файла; нет каталога — пусто.
pub(crate) fn read_all(tree: &Path, config: &Config) -> Result<Vec<Intake>, String> {
    let dir = tree.join(&config.doc).join("intake");
    let listing = match fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let mut paths = Vec::new();
    for item in listing {
        let item = item.map_err(|error| format!("{}: {error}", dir.display()))?;
        paths.push(item.path());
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

impl Gate {
    /// Шаг «срок заявки»: открытая заявка со сроком раньше даты проверяемого
    /// коммита — отказ `intake-expired`; все истёкшие — одним перечнем.
    #[dacc_derive::governed_by("adr-2026-065")]
    pub(super) fn intake_ttl(&mut self) -> Result<(), Fail> {
        let intakes = read_all(&self.tree, &self.config)
            .map_err(|problem| fail(format!("intake: {problem}")))?;
        if intakes.is_empty() {
            println!("intake: no intake records in the tree — step not run");
            self.skipped.push("intake");
            return Ok(());
        }
        let Some(today) = judged_day(&self.root, &self.at) else {
            println!(
                "intake: no committer date for {} — the due dates are not judged, step not run",
                self.at
            );
            self.skipped.push("intake");
            return Ok(());
        };
        let expired: Vec<&Intake> = intakes
            .iter()
            .filter(|intake| matches!(intake.standing(today), Standing::Expired(_)))
            .collect();
        let Some(first) = expired.first() else {
            self.passed += 1;
            return Ok(());
        };
        for intake in &expired {
            println!(
                "  intake {}: open and due {}, before the commit date {today}",
                intake.id, intake.due
            );
        }
        let more = match expired.len() - 1 {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        Err(Fail {
            step: format!(
                "intake: {} is open past its due date {} (commit date {today}){more}",
                first.id, first.due
            ),
            refusal: code::INTAKE_EXPIRED,
            exit_code: 1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(due: &str, outcome: &str) -> String {
        format!(
            "dacc_work::intake!(\"i-x\",\n    title: NonEmptyStr::new(\"due: date!(2020, 1, 1)\"),\n    // due: date!(2019, 1, 1)\n    opened: date!(2026, 10, 1),\n    due: {due},\n    outcome: {outcome},\n);\n"
        )
    }

    #[test]
    fn a_record_is_read_by_field_not_by_text() {
        let open = parse(
            "i-x",
            &record("dacc_core::date!(2026, 10, 15)", "IntakeOutcome::Open"),
        );
        assert_eq!(
            open,
            Ok(Intake {
                id: "i-x".into(),
                due: Day::new(2026, 10, 15).expect("день"),
                opened: Day::new(2026, 10, 1),
                open: true,
            })
        );
        // Запись без даты открытия читается: возраст неизвестен, срок судится.
        let unopened = parse(
            "i-x",
            "dacc_work::intake!(\"i-x\",\n    due: date!(2026, 10, 15),\n    outcome: IntakeOutcome::Open,\n);\n",
        );
        assert!(unopened.is_ok_and(|intake| intake.opened.is_none() && intake.open));
        let decided = parse(
            "i-x",
            &record(
                "date!(2026, 10, 15)",
                "IntakeOutcome::Rejected { reason: NonEmptyStr::new(\"Open\") }",
            ),
        );
        assert!(decided.is_ok_and(|intake| !intake.open));
        // Исходы решения 69 закрывают заявку, как `Rejected` и `DecidedBy`.
        for outcome in [
            "IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_x) }",
            "IntakeOutcome::Noted { reason: NonEmptyStr::new(\"Open\") }",
        ] {
            let closed = parse("i-x", &record("date!(2026, 10, 15)", outcome));
            assert!(closed.is_ok_and(|intake| !intake.open), "{outcome}");
        }
        parse(
            "i-x",
            &record("date!(2026, 10, 15)", "IntakeOutcome::Weird"),
        )
        .expect_err("неизвестный исход записи принят");
        parse("i-x", &record("2026-10-15", "IntakeOutcome::Open"))
            .expect_err("дата строкой вместо date! принята");
    }

    #[test]
    fn expiry_is_strictly_after_the_due_day() {
        let day = |d| Day::new(2026, 10, d).expect("день");
        let intake = |open| Intake {
            id: "i".into(),
            due: day(10),
            opened: Some(day(2)),
            open,
        };
        assert_eq!(intake(true).standing(day(11)), Standing::Expired(1));
        assert_eq!(intake(true).standing(day(10)), Standing::Near(0));
        assert_eq!(intake(true).standing(day(3)), Standing::Near(7));
        assert_eq!(intake(true).standing(day(2)), Standing::Quiet);
        assert_eq!(intake(false).standing(day(30)), Standing::Quiet);
    }

    #[test]
    fn age_counts_days_from_the_opening_and_never_goes_negative() {
        let day = |d| Day::new(2026, 10, d).expect("день");
        let intake = Intake {
            id: "i".into(),
            due: day(30),
            opened: Some(day(5)),
            open: true,
        };
        assert_eq!(intake.age_days(day(5)), Some(0));
        assert_eq!(intake.age_days(day(20)), Some(15));
        assert_eq!(intake.age_days(day(3)), Some(0));
        let unopened = Intake {
            opened: None,
            ..intake
        };
        assert_eq!(unopened.age_days(day(20)), None);
    }
}
