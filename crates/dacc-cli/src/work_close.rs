//! Закрытие среза: обязательства, незавершённые работы, контракт спецификации.

use crate::code;
use crate::record::{anchor_list_is_empty, field_value, flat, last_ident, record_fields};
use crate::work::{message, record_and_commit, refused, usage, Refusal};
use crate::work_context::{Context, Record};
use crate::{config, git};
use dacc_journal::{time, Event, Kind, Stage, Subject};
use std::fs;

pub(crate) fn close(id: &str, trailers: &[String]) -> Result<u8, Refusal> {
    let number = match Subject::parse(id) {
        Some(Subject::Slice(number)) => number,
        _ => {
            return Err(usage(
                code::SLICE_ID,
                format!("{id} is not a slice id of the form s-versioning"),
            ))
        }
    };
    let context = Context::open_for_write()?;
    let (slice, works) = check_closable(&context, id, &number)?;
    let Some((first, first_work)) = works.first() else {
        return Err(refused(
            code::SLICE_NO_WORKS,
            format!("slice {id} has no works"),
        ));
    };
    let area = first_work.area(first)?;
    let event = Event::new(Subject::Slice(number), time::now(), Kind::Closed);
    let message = message(
        &config::fill(&context.repo.config.subject_slice_closed, area, id),
        &slice.title,
        &format!("Dacc-Slice: {id}"),
        trailers,
    );
    record_and_commit(&context.repo, vec![event], &message)
}

/// Что `work done` делает со срезом приземляемой работы (ADR-2026-063).
pub(crate) enum Autoclose {
    /// Работа не последняя в срезе, среза нет или он уже закрыт.
    NotLast,
    /// Работа последняя и контракт исполняется: коммит несёт это событие.
    Close(Box<Event>),
    /// Работа последняя, но срез закрыть нельзя: причина отказа.
    Stays(String),
}

/// Решение о закрытии среза работы `landing` тем же коммитом, которым она
/// приземляется. Условия — те же, что у `slice close` и `status`
/// (`check_closable_landing`): логика не дублируется.
pub(crate) fn on_landing(context: &Context, landing: &str, slice: Option<&str>) -> Autoclose {
    let Some(slice) = slice else {
        return Autoclose::NotLast;
    };
    match check_closable_landing(context, slice, slice, Some(landing)) {
        Ok(_) => Autoclose::Close(Box::new(Event::new(
            Subject::Slice(slice.to_owned()),
            time::now(),
            Kind::Closed,
        ))),
        Err(refusal)
            if matches!(
                refusal.code(),
                code::SLICE_UNFINISHED | code::SLICE_ALREADY_CLOSED | code::WORK_NOT_IN_PLAN
            ) =>
        {
            Autoclose::NotLast
        }
        Err(refusal) => Autoclose::Stays(refusal.reason().to_owned()),
    }
}

/// Срез можно закрыть: он в плане, не закрыт, обязательства погашены, у него
/// есть работы и все завершены, контракт спецификации исполняется. Те же
/// проверки исполняет `slice close` и показывает `status`; возвращает запись
/// среза и его работы.
pub(crate) fn check_closable(
    context: &Context,
    id: &str,
    number: &str,
) -> Result<(Record, Vec<(String, Record)>), Refusal> {
    check_closable_landing(context, id, number, None)
}

/// То же, считая работу `landing` приземлённой: `work done` решает о закрытии
/// среза в коммите, которым приземляет последнюю работу (ADR-2026-063).
pub(crate) fn check_closable_landing(
    context: &Context,
    id: &str,
    number: &str,
    landing: Option<&str>,
) -> Result<(Record, Vec<(String, Record)>), Refusal> {
    let slice = context.slice(id)?;
    if let Some(file) = context.journal.closed_slices.get(number) {
        return Err(refused(
            code::SLICE_ALREADY_CLOSED,
            format!("slice {id} is already closed by event {file}"),
        ));
    }
    let all = context.works()?;
    check_obligations(context, id, number, &all, landing)?;
    let works: Vec<(String, Record)> = all
        .into_iter()
        .filter(|(_, work)| work.slice.as_deref() == Some(number))
        .collect();
    if works.is_empty() {
        return Err(refused(
            code::SLICE_NO_WORKS,
            format!("slice {id} has no works"),
        ));
    }
    let unfinished: Vec<String> = works
        .iter()
        .filter(|(n, _)| landing != Some(n.as_str()) && !context.journal.stage(n).is_finished())
        .map(|(n, _)| n.clone())
        .collect();
    if !unfinished.is_empty() {
        return Err(refused(
            code::SLICE_UNFINISHED,
            format!(
                "slice {id} is not closed: {} not finished",
                unfinished.join(", ")
            ),
        ));
    }
    check_contract(context, id, &slice)?;
    Ok((slice, works))
}

/// Контракт спецификации имеет исполнителя (работа w-contract-close-gate):
/// закрытие среза требует записи инварианта своей спецификации со статусом
/// Enforced и живым якорем enforced_by. Живость якоря — путь к константе,
/// порождённой сканом: неживой якорь не компилируется, а пустой список здесь
/// отвергается как контракт без исполнителя.
fn check_contract(context: &Context, id: &str, slice: &Record) -> Result<(), Refusal> {
    let spec = slice.specification.as_deref().ok_or_else(|| {
        refused(
            code::CONTRACT_UNENFORCED,
            format!("slice {id} has no specification: the contract has no executor"),
        )
    })?;
    let dir = context
        .repo
        .root
        .join(format!("{}/invariant", context.repo.config.doc));
    let mut found = 0;
    for (record_id, text) in crate::access::records(&dir) {
        let fields = record_fields(&text);
        // Спецификация сравнивается идентификатором: форма пути и переносы не
        // участвуют в сравнении.
        let linked = field_value(&fields, "specification")
            .and_then(last_ident)
            .is_some_and(|linked| linked.replace('_', "-") == spec.replace('_', "-"));
        if !linked {
            continue;
        }
        found += 1;
        let status = field_value(&fields, "status").unwrap_or_default();
        if !flat(status).starts_with("InvariantStatus::Enforced") {
            return Err(refused(
                code::CONTRACT_UNENFORCED,
                format!("invariant {record_id} of {spec} is not Enforced"),
            ));
        }
        // Пустой якорь ловится в любой форме записи: комментарии сняты, пробелы
        // схлопнуты, значение прочитано сбалансированной группой.
        if anchor_list_is_empty(field_value(&fields, "enforced_by").unwrap_or_default()) {
            return Err(refused(
                code::CONTRACT_UNENFORCED,
                format!("invariant {record_id} of {spec} has no live anchor"),
            ));
        }
        // Enforced без тестового якоря — заявление, а не доказательство
        // (работа w-enforced-needs-tests): статус требует якоря на исполняемый
        // тест, который калитка гоняет на каждом дереве.
        if anchor_list_is_empty(field_value(&fields, "tests").unwrap_or_default()) {
            return Err(refused(
                code::CONTRACT_UNENFORCED,
                format!("invariant {record_id} of {spec} has no test anchor"),
            ));
        }
    }
    if found == 0 {
        return Err(refused(
            code::CONTRACT_UNENFORCED,
            format!("specification {spec} has no invariant record: the contract has no executor"),
        ));
    }
    Ok(())
}

/// Обязательство работ среза погашено приземлённой работой (решение 35, работа
/// w-close-obligation): закрытие среза с непогашенным отказывает кодом
/// obligation-not-redeemed и называет обязательство. Читаются обязательства
/// реестра и происхождения работ; погашение — приземлённая работа любого среза
/// с происхождением `WorkOrigin::Obligation`.
fn check_obligations(
    context: &Context,
    id: &str,
    number: &str,
    works: &[(String, Record)],
    landing: Option<&str>,
) -> Result<(), Refusal> {
    let registry = registry_obligations(&context.repo);
    for (work_id, work) in works {
        if work.slice.as_deref() != Some(number) {
            continue;
        }
        let Some(obligation) = &work.obligation else {
            continue;
        };
        if !registry.iter().any(|known| known == obligation) {
            continue;
        }
        let redeemed = works.iter().any(|(other, candidate)| {
            candidate.obligation.as_deref() == Some(obligation.as_str())
                && (landing == Some(other.as_str())
                    || matches!(
                        context.journal.stage(other),
                        Stage::Landed | Stage::LandedFromHistory
                    ))
        });
        if !redeemed {
            return Err(refused(
                code::OBLIGATION_NOT_REDEEMED,
                format!(
                    "slice {id} carries obligation {obligation} of work {work_id}: no landed work with WorkOrigin::Obligation redeems it"
                ),
            ));
        }
    }
    Ok(())
}

/// Обязательства реестра: slug записей каталога `obligation` (решение 35).
fn registry_obligations(repo: &git::Repo) -> Vec<String> {
    let dir = repo.root.join(format!("{}/obligation", repo.config.doc));
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(Subject::Obligation(slug)) = name.strip_suffix(".rs").and_then(Subject::parse) {
            out.push(slug);
        }
    }
    out
}
