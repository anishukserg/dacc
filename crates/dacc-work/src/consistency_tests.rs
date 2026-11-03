//! Тесты сверок записей между собой: норма о радиусе Toil и состояние работы (дефект, работа
//! w-toil-landed-radius).

use super::*;
use crate::optional::WorkItemOptional;
use dacc_core::{AdrRef, NonEmptyStr, SliceRef};

dacc_core::declare_taxonomy! { Subsystem => [Core] }

const RADII: [BlastRadius; 5] = [
    BlastRadius::Local,
    BlastRadius::Crate,
    BlastRadius::Contract,
    BlastRadius::Persistent,
    BlastRadius::Irreversible,
];

const STATES: [WorkState; 5] = [
    WorkState::Planned,
    WorkState::Started,
    WorkState::Landed,
    WorkState::LandedFromHistory,
    WorkState::Abandoned,
];

fn toil(id: &'static str, radius: BlastRadius) -> WorkItem {
    WorkItem {
        id,
        title: NonEmptyStr::new("рутина"),
        slice: SliceRef::__from_scan("s-003"),
        origin: WorkOrigin::Toil {
            justification: NonEmptyStr::new("рутина"),
        },
        taxon: Subsystem::Core,
        radius,
        outcome: NonEmptyStr::new("готово"),
        optional: WorkItemOptional::NONE,
    }
}

fn decision(id: &'static str, radius: BlastRadius) -> WorkItem {
    WorkItem {
        origin: WorkOrigin::Decision(AdrRef::__from_scan("adr-2026-001")),
        ..toil(id, radius)
    }
}

/// Состояние работы `id` в свёртке журнала.
fn in_state(id: &'static str, state: WorkState) -> [(WorkRef, WorkState); 1] {
    [(WorkRef::__from_scan(id), state)]
}

/// Посаженная работа Toil с радиусом выше Local — прошлое, а не нарушение: норма судит работу, у
/// которой события ещё впереди. Запланированная и начатая такая работа нарушает; посаженная,
/// посаженная из истории и снятая — нет. Таблица по всем радиусам и всем состояниям.
#[test]
fn a_toil_work_above_local_is_judged_until_it_is_finished() {
    for radius in RADII {
        let work = toil("w-001", radius);
        for state in STATES {
            let expected = radius == BlastRadius::Local || state.is_finished();
            assert_eq!(
                toil_radius_settled(&work, &in_state("w-001", state)),
                expected,
                "Toil {radius:?} in {state:?}"
            );
        }
    }
}

/// Явная таблица для Crate: те же ответы, записанные поимённо, а не выведенные из предиката
/// завершённости, на который опирается таблица выше.
#[test]
fn the_crate_row_names_each_state() {
    let work = toil("w-001", BlastRadius::Crate);
    let settled = |state| toil_radius_settled(&work, &in_state("w-001", state));
    assert!(!settled(WorkState::Planned));
    assert!(!settled(WorkState::Started));
    assert!(settled(WorkState::Landed));
    assert!(settled(WorkState::LandedFromHistory));
    assert!(settled(WorkState::Abandoned));
}

/// Работа не Toil радиус не ограничивает ни в одном состоянии.
#[test]
fn a_work_of_another_origin_is_never_judged_by_the_norm() {
    for radius in RADII {
        let work = decision("w-001", radius);
        for state in STATES {
            assert!(
                toil_radius_settled(&work, &in_state("w-001", state)),
                "{radius:?} in {state:?}"
            );
        }
        assert!(toil_radius_settled(&work, &[]));
    }
}

/// Работы нет в свёртке — расхождение с файлом, а не посаженная работа: Toil выше Local судится,
/// как у `not_abandoned` поиск закрыт. Local и не-Toil от свёртки не зависят.
#[test]
fn a_work_missing_from_the_fold_is_judged() {
    assert!(!toil_radius_settled(
        &toil("w-001", BlastRadius::Crate),
        &[]
    ));
    assert!(toil_radius_settled(&toil("w-001", BlastRadius::Local), &[]));
    assert!(toil_radius_settled(
        &decision("w-001", BlastRadius::Crate),
        &[]
    ));
}

/// Состояние берётся у самой работы: посаженная соседка её не освобождает, и идентификатор,
/// который лишь начинается так же, — другая работа.
#[test]
fn the_state_is_read_from_the_work_itself() {
    let work = toil("w-001", BlastRadius::Crate);
    let neighbour_landed = [
        (WorkRef::__from_scan("w-002"), WorkState::Landed),
        (WorkRef::__from_scan("w-001"), WorkState::Started),
    ];
    assert!(!toil_radius_settled(&work, &neighbour_landed));
    let longer_id_landed = [(WorkRef::__from_scan("w-0010"), WorkState::Landed)];
    assert!(!toil_radius_settled(&work, &longer_id_landed));
    let own_landed = [
        (WorkRef::__from_scan("w-002"), WorkState::Started),
        (WorkRef::__from_scan("w-001"), WorkState::Landed),
    ];
    assert!(toil_radius_settled(&work, &own_landed));
}

/// Прежняя сверка цела: она по-прежнему не знает о состояниях и судит Toil выше Local всегда, её
/// может звать `build.rs`, собранный из отдельных функций.
#[test]
fn the_stateless_check_is_unchanged() {
    for radius in RADII {
        assert_eq!(
            toil_within_local_radius(&toil("w-001", radius)),
            radius == BlastRadius::Local
        );
    }
}
