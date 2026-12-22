//! Тесты сверок записей между собой: норма о радиусе Toil и состояние работы (дефект, работа
//! w-toil-landed-radius) и храповик состояний ограничений (дефект, работа
//! w-1-1-0-limitation-ratchet).

use super::*;
use crate::optional::{LimitationOptional, LimitationStatusClass, WorkItemOptional};
use crate::schema::limitation_status_class;
use dacc_core::{AdrRef, LimitationRef, NonEmptyStr, RfcRef, SliceRef};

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

fn limitation(id: &'static str, status: LimitationStatus) -> Limitation {
    Limitation {
        id,
        title: NonEmptyStr::new("ограничение"),
        violated: NonEmptyStr::new("расхождение"),
        optional: LimitationOptional { status },
    }
}

/// Работа Divergence, объявляющая ограничение `limitation`.
fn divergence(id: &'static str, limitation: &'static str) -> WorkItem {
    WorkItem {
        origin: WorkOrigin::Divergence {
            specification: RfcRef::__from_scan("rfc-2026-002"),
            limitation: LimitationRef::__from_scan(limitation),
        },
        ..toil(id, BlastRadius::Crate)
    }
}

fn defect(id: &'static str) -> WorkItem {
    WorkItem {
        origin: WorkOrigin::Defect {
            specification: RfcRef::__from_scan("rfc-2026-002"),
            violated: NonEmptyStr::new("нарушенное"),
        },
        ..toil(id, BlastRadius::Crate)
    }
}

/// Приговор для ограничения при работах и их состояниях в свёртке журнала.
fn verdict(limitation: &Limitation, works: &[(&WorkItem, WorkState)]) -> LimitationLifecycle {
    let items: Vec<&WorkItem> = works.iter().map(|(work, _)| *work).collect();
    let states: Vec<(WorkRef, WorkState)> = works
        .iter()
        .map(|(work, state)| (WorkRef::__from_scan(work.id), *state))
        .collect();
    limitation_lifecycle(limitation, &items, &states)
}

const CLOSED: LimitationLifecycle = LimitationLifecycle::LiveYetAWorkLanded;
const OPEN: LimitationLifecycle = LimitationLifecycle::Consistent;
const UNLANDED: LimitationLifecycle = LimitationLifecycle::ResolvedByUnlandedWork;
const ABANDONED: LimitationLifecycle = LimitationLifecycle::ResolvedByAbandonedWork;
const WRONG: LimitationLifecycle = LimitationLifecycle::ResolvedByWrongOrigin;

/// Приговор «пока записи объявляет работа Divergence в работе», называющий эту работу.
const fn in_flight(work: &'static str) -> LimitationLifecycle {
    LimitationLifecycle::ResolvedWhileWorkInFlight(work)
}

/// Живое ограничение закрыто, когда хотя бы одна объявляющая работа приземлена (в том числе из
/// истории) и ни одна не запланирована и не начата; снятая работа в счёт не идёт ни за, ни против.
/// Без объявляющих работ, с одними снятыми, запланированной или начатой — ограничение честно живо.
#[test]
fn a_live_limitation_is_closed_by_landed_works_alone() {
    use WorkState::{Abandoned, Landed, LandedFromHistory, Planned, Started};
    let live = limitation("l-x", LimitationStatus::Live);
    let (one, two) = (divergence("w-001", "l-x"), divergence("w-002", "l-x"));
    assert_eq!(verdict(&live, &[]), OPEN, "ни одной объявляющей работы");
    for (first, expected) in [
        (Landed, CLOSED),
        (LandedFromHistory, CLOSED),
        (Abandoned, OPEN),
        (Planned, OPEN),
        (Started, OPEN),
    ] {
        assert_eq!(verdict(&live, &[(&one, first)]), expected, "{first:?}");
    }
    // Две работы: порядок не важен, а работа в работе держит ограничение живым.
    for (first, second, expected) in [
        (Landed, Landed, CLOSED),
        (Landed, LandedFromHistory, CLOSED),
        (Landed, Abandoned, CLOSED),
        (Abandoned, Landed, CLOSED),
        (Abandoned, Abandoned, OPEN),
        (Landed, Started, OPEN),
        (Started, Landed, OPEN),
        (Landed, Planned, OPEN),
        (Planned, LandedFromHistory, OPEN),
    ] {
        assert_eq!(
            verdict(&live, &[(&one, first), (&two, second)]),
            expected,
            "{first:?} и {second:?}"
        );
    }
}

/// Объявляет ограничение только Divergence с его slug: приземлённая работа другого ограничения,
/// работа Defect и работа без объявления ограничение не закрывают. Работа, которой нет в свёртке,
/// не приземлена: ограничение остаётся живым.
#[test]
fn only_a_divergence_work_naming_the_limitation_closes_it() {
    let live = limitation("l-x", LimitationStatus::Live);
    let (other, bare, own) = (
        divergence("w-001", "l-y"),
        defect("w-002"),
        divergence("w-003", "l-x"),
    );
    let landed = WorkState::Landed;
    assert_eq!(verdict(&live, &[(&other, landed)]), OPEN);
    assert_eq!(verdict(&live, &[(&bare, landed)]), OPEN);
    assert_eq!(verdict(&live, &[(&own, landed), (&other, landed)]), CLOSED);
    assert_eq!(limitation_lifecycle(&live, &[&own], &[]), OPEN);
}

/// Состояние `Resolved(w)` судится по самой работе: Divergence с slug ограничения или Defect и
/// приземление, в том числе из истории. Запланированная и начатая работа не приземлена, снятая
/// не приземлится никогда, и у каждого из двух случаев свой приговор.
#[test]
fn a_resolved_limitation_needs_a_landed_work_of_the_right_origin() {
    use WorkState::{Abandoned, Landed, LandedFromHistory, Planned, Started};
    let resolved = limitation(
        "l-x",
        LimitationStatus::Resolved(WorkRef::__from_scan("w-001")),
    );
    let declaring = divergence("w-001", "l-x");
    let defect = defect("w-001");
    for (state, expected) in [
        (Landed, OPEN),
        (LandedFromHistory, OPEN),
        (Planned, UNLANDED),
        (Started, UNLANDED),
        (Abandoned, ABANDONED),
    ] {
        assert_eq!(
            verdict(&resolved, &[(&declaring, state)]),
            expected,
            "{state:?}"
        );
        assert_eq!(
            verdict(&resolved, &[(&defect, state)]),
            expected,
            "Defect {state:?}"
        );
    }
    // Работы нет в свёртке — не приземлена, но и не снята.
    assert_eq!(
        limitation_lifecycle(&resolved, &[&declaring], &[]),
        UNLANDED
    );
}

/// Пока запись объявляет работа Divergence, запланированная или начатая, `Resolved` отказывает, и
/// приговор называет эту работу: приземлённый Defect о другом обещании, приземлённая объявляющая
/// работа рядом и любая цель судятся одинаково. Снятая и приземлённая объявляющие работы рядом не
/// держат. Работа, которой нет в свёртке, не приземлена: запись остаётся за ней, как у Live.
#[test]
fn a_resolved_limitation_waits_for_a_declaring_work_in_flight() {
    use WorkState::{Abandoned, Landed, LandedFromHistory, Planned, Started};
    let resolved = limitation(
        "l-x",
        LimitationStatus::Resolved(WorkRef::__from_scan("w-001")),
    );
    let (unrelated, own, other) = (
        defect("w-001"),
        divergence("w-002", "l-x"),
        divergence("w-003", "l-y"),
    );
    for state in [Planned, Started] {
        assert_eq!(
            verdict(&resolved, &[(&unrelated, Landed), (&own, state)]),
            in_flight("w-002"),
            "{state:?}"
        );
    }
    for state in [Abandoned, Landed, LandedFromHistory] {
        assert_eq!(
            verdict(&resolved, &[(&unrelated, Landed), (&own, state)]),
            OPEN,
            "{state:?}"
        );
    }
    // Объявляющая работа другого ограничения записи не держит.
    assert_eq!(
        verdict(&resolved, &[(&unrelated, Landed), (&other, Started)]),
        OPEN
    );
    // Целевая работа Divergence приземлена, а вторая объявляющая в работе.
    let target = divergence("w-001", "l-x");
    assert_eq!(
        verdict(&resolved, &[(&target, Landed), (&own, Started)]),
        in_flight("w-002")
    );
    // Первая в работе названа, когда их две.
    let second = divergence("w-004", "l-x");
    assert_eq!(
        verdict(
            &resolved,
            &[(&unrelated, Landed), (&own, Started), (&second, Planned)]
        ),
        in_flight("w-002")
    );
    // Нет в свёртке — держит.
    let states = [(WorkRef::__from_scan("w-001"), Landed)];
    assert_eq!(
        limitation_lifecycle(&resolved, &[&unrelated, &own], &states),
        in_flight("w-002")
    );
    // Не приземлённая цель судится раньше: она сама и есть работа в работе.
    let unlanded_target = divergence("w-001", "l-x");
    assert_eq!(verdict(&resolved, &[(&unlanded_target, Started)]), UNLANDED);
}

/// Работа чужого происхождения ограничение не снимает: Divergence другого ограничения, Toil, решение.
/// Приземление этого не лечит, и случай судится раньше приземления: он тот же в любом состоянии.
/// Работы нет среди записей — она ничего не объявляет.
#[test]
fn a_resolved_limitation_by_a_work_that_does_not_declare_it_is_wrong_origin() {
    let resolved = limitation(
        "l-x",
        LimitationStatus::Resolved(WorkRef::__from_scan("w-001")),
    );
    let foreign = [
        divergence("w-001", "l-y"),
        divergence("w-001", "l-xx"),
        toil("w-001", BlastRadius::Local),
        decision("w-001", BlastRadius::Local),
    ];
    for work in &foreign {
        for state in STATES {
            assert_eq!(verdict(&resolved, &[(work, state)]), WRONG, "{state:?}");
        }
    }
    assert_eq!(limitation_lifecycle(&resolved, &[], &[]), WRONG);
}

/// Состояние берётся у самой названной работы: приземлённая соседка её не освобождает, и
/// идентификатор, который лишь начинается так же, — другая работа.
#[test]
fn the_named_work_is_read_by_its_own_id() {
    let resolved = limitation(
        "l-x",
        LimitationStatus::Resolved(WorkRef::__from_scan("w-001")),
    );
    let named = divergence("w-001", "l-x");
    let neighbour = divergence("w-0010", "l-x");
    let works: [&WorkItem; 2] = [&neighbour, &named];
    let states = [
        (WorkRef::__from_scan("w-0010"), WorkState::Landed),
        (WorkRef::__from_scan("w-001"), WorkState::Started),
    ];
    assert_eq!(limitation_lifecycle(&resolved, &works, &states), UNLANDED);
}

/// Принятое храповик не судит, какие бы работы его ни объявляли: у принятого свой судья.
#[test]
fn an_accepted_limitation_gets_no_verdict() {
    let accepted = limitation(
        "l-x",
        LimitationStatus::Accepted(NonEmptyStr::new("не чиним")),
    );
    let landed = divergence("w-001", "l-x");
    for state in STATES {
        assert_eq!(verdict(&accepted, &[(&landed, state)]), OPEN, "{state:?}");
    }
    assert_eq!(verdict(&accepted, &[]), OPEN);
}

/// Прежняя сверка цела: `limitations_declared` по-прежнему не знает состояний, живое ограничение
/// с приземлённой работой для неё объявлено, а ограничение без работы — нет.
#[test]
fn the_stateless_declaration_check_is_unchanged() {
    let live = limitation("l-x", LimitationStatus::Live);
    let landed = divergence("w-001", "l-x");
    assert!(limitations_declared(&[&live], &[&landed]));
    assert!(!limitations_declared(&[&live], &[]));
}

/// Класс статуса различает три формы значения, какую бы причину или работу они ни несли:
/// скан сверяет с ним класс, прочитанный из текста записи.
#[test]
fn the_status_class_names_the_form_of_the_value() {
    let status = |status| limitation_status_class(&limitation("l-x", status));
    assert_eq!(status(LimitationStatus::Live), LimitationStatusClass::Live);
    assert_eq!(
        status(LimitationStatus::Accepted(NonEmptyStr::new("не чиним"))),
        LimitationStatusClass::Accepted
    );
    assert_eq!(
        status(LimitationStatus::Resolved(WorkRef::__from_scan("w-001"))),
        LimitationStatusClass::Resolved
    );
}
