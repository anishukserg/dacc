//! Задачная модель агентов (работа w-work-next): `cargo dacc work next`
//! берёт следующую задачу с допуском и держит лимит незавершённой работы.
//!
//! Допуск — запланированная работа открытого среза в порядке плана; взятая
//! задача получает событие `started` под межпроцессным локом журнала, и
//! лимит из настройки `verification_capacity` (ADR-54) отказывает
//! переполнению кодом причины, называя занятые работы.
//!
//! Журнал у каждой связанной копии свой, поэтому работу и занятость делят ещё
//! и захваты в общем каталоге git (работа w-journal-claims): работа, взятая
//! другой копией, не выдаётся, а её захват занимает пропускную способность.

use crate::claims;
use crate::code;
use crate::config;
use crate::format::Format;
use crate::work::{
    message, record_and_commit_tailed, refused, stage_text, usage, Context, Refusal,
};
use dacc_journal::{time, Event, Kind, Stage, Subject};
use std::cell::Cell;

/// `cargo dacc work next [--format json]` — допуск следующей задачи.
pub(crate) fn next(format: Format) -> Result<u8, Refusal> {
    // xml поддержан map и where — как в слое доступа (работа w-machine-refusals).
    if format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    // Ранний отказ вне лока: журнал, который не сворачивается, не
    // допускает задач.
    let context = Context::open_for_write()?;
    let taken: Cell<Option<(String, String, usize, usize)>> = Cell::new(None);
    let claimed: Cell<Option<(String, String)>> = Cell::new(None);
    // Ответ допуска идёт хвостом коммита: вердикт остаётся последней строкой
    // (ADR-2026-064); в машинном формате объект печатается после коммита.
    let tail = || match (format, taken.take()) {
        (Format::Text | Format::Xml, Some(answer)) => {
            taken.set(Some(answer.clone()));
            let (id, title, wip, limit) = answer;
            format!("work {id} taken: {title}\nwip: {wip} of {limit}\n")
        }
        (_, answer) => {
            taken.set(answer);
            String::new()
        }
    };
    let outcome = record_and_commit_tailed(
        &context.repo,
        || {
            let context = Context::open()?;
            let works = context.works()?;
            let limit = context.repo.config.verification_capacity;
            // Захваты других копий: их работы журнал этой копии ещё не видит.
            let foreign = claims::foreign(&context.repo);
            let mut inflight: Vec<String> = works
                .iter()
                .filter(|(number, _)| context.journal.stage(number) == Stage::Started)
                .map(|(number, _)| number.clone())
                .collect();
            for claim in &foreign {
                let stage = context.journal.stage(&claim.work);
                if stage == Stage::Planned && !inflight.contains(&claim.work) {
                    inflight.push(claim.work.clone());
                }
            }
            if inflight.len() >= limit {
                return Err(refused(
                code::WIP_LIMIT,
                format!(
                    "the verification capacity {limit} is reached: {} is in flight; land or drop a work first",
                    inflight.join(", ")
                ),
            ));
            }
            // Допуск пропускает дефектную запись без таксона и берёт следующую:
            // одна испорченная запись не ставит всю очередь (работа
            // w-machine-refusals).
            let candidate = works.iter().find(|(number, work)| {
                context.journal.stage(number) == Stage::Planned
                    && !foreign.iter().any(|claim| claim.work == *number)
                    && work.area.is_some()
                    && work
                        .slice
                        .as_deref()
                        .is_none_or(|slice| !context.journal.closed_slices.contains_key(slice))
            });
            let Some((number, work)) = candidate else {
                return Err(refused(
                code::NOTHING_TO_TAKE,
                "no admissible work: every planned work is finished, belongs to a closed slice, or its record has no taxon subsystem",
            ));
            };
            // Допуск выдачи (гипотеза H3, решение 52): радиус выдаваемой работы
            // сверяется с правами профиля исполнителя — работа выше допуска не
            // выдаётся, и отказ называет профиль и требуемое право.
            let records = crate::access::admission::rights_in_force(&context.repo, "HEAD")?;
            let admission = crate::access::admission::handout(
                &context.repo.root.join(&context.repo.config.doc),
                records,
                work.radius.as_deref(),
            );
            if !admission.allowed {
                let profile = if admission.profile.is_empty() {
                    "none".to_owned()
                } else {
                    admission.profile
                };
                return Err(refused(
                code::ADMISSION_DENIED,
                format!(
                    "work {number} is not handed out beyond the admission: profile {profile}, required right {}: {}",
                    admission.required, admission.reason
                ),
            ));
            }
            let id = number.clone();
            let area = work.area(&id)?.to_owned();
            // Автор работы — профиль, чей допуск проверен выше: приземление
            // сверяет с ним независимость проверки (w-land-independence).
            let started = Kind::Started {
                executor: Some(admission.profile.clone()),
            };
            let event = Event::new(Subject::Work(number.clone()), time::now(), started);
            let text = message(
                &config::fill(&context.repo.config.subject_started, &area, &id),
                &work.title,
                &format!("Dacc-Work: {id}"),
                &[],
            );
            // Захват — до события: у кого захват, тот и пишет started.
            let oid = claims::acquire(&context.repo, &id)?;
            claimed.set(Some((id.clone(), oid)));
            taken.set(Some((id, work.title.clone(), inflight.len() + 1, limit)));
            Ok((vec![event], text))
        },
        &tail,
    );
    // Коммит события не удался — захват не должен пережить несостоявшуюся
    // выдачу.
    let code = match outcome {
        Ok(code) => code,
        Err(refusal) => {
            release_claimed(&context, claimed.take());
            return Err(refusal);
        }
    };
    if code != 0 {
        release_claimed(&context, claimed.take());
        return Ok(code);
    }
    let Some((id, title, wip, limit)) = taken.into_inner() else {
        return Ok(0);
    };
    match format {
        // Ответ допуска — данные исхода; исход идёт последней строкой.
        Format::Json => crate::outcome::data(
            "admitted",
            format!(
                "{{\"schema\": \"dacc-next\", \"work\": {{\"id\": {}, \"state\": {}, \"title\": {}}}, \"wip\": {{\"taken\": {wip}, \"limit\": {limit}}}}}",
                crate::format::string(&id),
                crate::format::string(stage_text(Stage::Started)),
                crate::format::string(&title)
            ),
        ),
        // Текстовый ответ уже напечатан хвостом коммита.
        Format::Text | Format::Xml => {}
    }
    Ok(0)
}

/// Снимает захват, взятый для выдачи, которая не состоялась.
fn release_claimed(context: &Context, claimed: Option<(String, String)>) {
    if let Some((id, oid)) = claimed {
        claims::release_object(&context.repo, &id, &oid);
    }
}
