//! Читающие команды на замороженном образце реестра: одна проверка на команду, данные образца — в
//! `Case`. `frozen_registry_tools` (образец прежней формы) и `frozen_facade_tools` (образец на одном
//! фасаде) называют только ожидаемое: идентификаторы, состояния, счётчики. Обвязка репозитория
//! (`Sample::repo`) у них общая, а её сведение между бинарями — отдельная работа.

use crate::common::frozen::{listed, Sample};
use crate::common::TempRepo;

/// Что читающие команды обязаны увидеть в образце.
pub(crate) struct Case {
    pub(crate) sample: Sample,
    /// Начало имени временного репозитория.
    pub(crate) tag: &'static str,
    /// Работа в полёте: её называет `status`.
    pub(crate) in_flight: &'static str,
    /// Что `ls <вид>` обязан перечислить.
    pub(crate) kinds: &'static [(&'static str, &'static [&'static str])],
    /// Ответ `ls adr` с записью, у которой секция после `;`: строка целиком (`adr_whole`: это весь
    /// ответ) или её начало.
    pub(crate) adr_line: &'static str,
    pub(crate) adr_whole: bool,
    /// Приземлённые работы `ls work --status landed` и одна, которой там нет.
    pub(crate) landed: &'static [&'static str],
    pub(crate) not_landed: &'static str,
    /// `show <работа>` содержит эти тексты; `show <решение с секцией>` содержит `status: …;`.
    pub(crate) show_work: &'static str,
    pub(crate) show_contains: &'static [&'static str],
    pub(crate) show_adr_with_section: &'static str,
    /// `refs adr-2026-001` называет эти связи.
    pub(crate) refs_links: &'static [&'static str],
    /// Состояния работ, закрытый срез, счётчики `map` и тексты `map --format json`.
    pub(crate) states: &'static [(&'static str, &'static str)],
    pub(crate) closed_slice: &'static str,
    pub(crate) map_counters: &'static [&'static str],
    pub(crate) map_json_contains: &'static [&'static str],
    /// `where --file` на разметке образца называет эти тексты.
    pub(crate) place_file: &'static str,
    pub(crate) place_contains: &'static [&'static str],
}

fn sample_repo(case: &Case, step: &str) -> TempRepo {
    case.sample.repo(&format!("{}-{step}", case.tag))
}

/// Положение одним вызовом: работа в полёте названа, устаревшего нет, правила образца проходят.
pub(crate) fn status(case: &Case) {
    let repo = sample_repo(case, "status");
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("STATUS OK"), "{}", run.output());
    assert!(run.stdout.contains(case.in_flight), "{}", run.output());
    assert!(run.stdout.contains("stale: none"), "{}", run.output());
    assert!(run.stdout.contains("rules: ok"), "{}", run.output());
    assert!(run.stdout.contains("intakes: none"), "{}", run.output());

    let json = repo.tool(&["status", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(json.stdout.contains(case.in_flight), "{}", json.output());
}

/// Каждый вид записи виден в перечне, а статус записи с секцией после `;` читается из значения
/// поля: он стоит последним перед `;`.
pub(crate) fn ls(case: &Case) {
    let repo = sample_repo(case, "ls");
    for (kind, ids) in case.kinds {
        let run = repo.tool(&["ls", kind]);
        assert_eq!(run.code, 0, "ls {kind}: {}", run.output());
        for id in *ids {
            assert!(
                listed(&run.stdout, id),
                "ls {kind} без {id}: {}",
                run.output()
            );
        }
    }
    let adr = repo.tool(&["ls", "adr"]);
    if case.adr_whole {
        assert_eq!(
            adr.stdout,
            case.adr_line,
            "статус записи с `;`: {}",
            adr.output()
        );
    } else {
        assert!(
            adr.stdout
                .lines()
                .any(|line| line.starts_with(case.adr_line)),
            "статус записи с `;`: {}",
            adr.output()
        );
    }
    let landed = repo.tool(&["ls", "work", "--status", "landed"]);
    assert_eq!(landed.code, 0, "{}", landed.output());
    for id in case.landed {
        assert!(listed(&landed.stdout, id), "{}", landed.output());
    }
    assert!(
        !listed(&landed.stdout, case.not_landed),
        "{}",
        landed.output()
    );
}

/// Запись показывается текстом, а связи входят и выходят: решение читают работа и другие записи.
pub(crate) fn show_and_refs(case: &Case) {
    let repo = sample_repo(case, "show");
    let show = repo.tool(&["show", case.show_work]);
    assert_eq!(show.code, 0, "{}", show.output());
    for text in case.show_contains {
        assert!(show.stdout.contains(text), "{}", show.output());
    }
    let semicolon = repo.tool(&["show", case.show_adr_with_section]);
    assert_eq!(semicolon.code, 0, "{}", semicolon.output());
    assert!(
        semicolon.stdout.contains("status: DocStatus::Active;"),
        "{}",
        semicolon.output()
    );

    let refs = repo.tool(&["refs", "adr-2026-001"]);
    assert_eq!(refs.code, 0, "{}", refs.output());
    for linked in case.refs_links {
        assert!(refs.stdout.contains(linked), "{linked}: {}", refs.output());
    }
}

/// Состояние работ — свёртка журнала образца; `map` считает те же работы.
pub(crate) fn work_state_and_map(case: &Case) {
    let repo = sample_repo(case, "state");
    let states = repo.tool(&["work", "state"]);
    assert_eq!(states.code, 0, "{}", states.output());
    for (id, state) in case.states {
        let prefix = format!("{id}  {state}");
        assert!(
            states.stdout.lines().any(|line| line.starts_with(&prefix)),
            "{prefix}: {}",
            states.output()
        );
    }
    let closed = format!("closed slices: {}", case.closed_slice);
    assert!(states.stdout.contains(&closed), "{}", states.output());

    let map = repo.tool(&["map"]);
    assert_eq!(map.code, 0, "{}", map.output());
    for counter in case.map_counters {
        assert!(map.stdout.contains(counter), "{}", map.output());
    }
    if !case.map_json_contains.is_empty() {
        let json = repo.tool(&["map", "--format", "json"]);
        assert_eq!(json.code, 0, "{}", json.output());
        for text in case.map_json_contains {
            assert!(json.stdout.contains(text), "{}", json.output());
        }
    }
}

/// Правила образца судит инструмент, место в коде отвечает по разметке.
pub(crate) fn rules_and_where(case: &Case) {
    let repo = sample_repo(case, "rules");
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );

    let place = repo.tool(&["where", "--file", case.place_file]);
    assert_eq!(place.code, 0, "{}", place.output());
    for text in case.place_contains {
        assert!(place.stdout.contains(text), "{}", place.output());
    }
}
