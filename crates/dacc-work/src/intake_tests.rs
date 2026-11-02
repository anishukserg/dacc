//! Тесты входящего: свёртка исходов и работ в `intakes_reconciled`.

use super::*;
use dacc_core::{BlastRadius, IntakeRef, SliceRef};

dacc_core::declare_taxonomy! { Subsystem => [Work] }

fn intake(id: &'static str, outcome: IntakeOutcome) -> Intake {
    intake_of(id, IntakeKind::Request, outcome)
}

fn intake_of(id: &'static str, kind: IntakeKind, outcome: IntakeOutcome) -> Intake {
    Intake::__record(
        id,
        NonEmptyStr::new("Нужен экспорт"),
        kind,
        NonEmptyStr::new("пилот nerpa"),
        AdmissionRef::__from_scan("a-maintainer"),
        CalendarDate::new(2026, 10, 1),
        CalendarDate::new(2026, 10, 15),
        outcome,
        None,
    )
}

fn work(id: &'static str, origin: WorkOrigin) -> WorkItem {
    WorkItem {
        id,
        title: NonEmptyStr::new("Экспорт"),
        slice: SliceRef::__from_scan("s-001"),
        origin,
        taxon: Subsystem::Work,
        radius: BlastRadius::Local,
        outcome: NonEmptyStr::new("готово"),
        optional: crate::WorkItemOptional::NONE,
    }
}

fn request(id: &'static str) -> WorkOrigin {
    WorkOrigin::Request(IntakeRef::__from_scan(id))
}

/// Работа из заявки приземляет код: Request — не исследование и не дефект.
#[test]
fn a_request_work_lands_code() {
    assert!(request("i-001").lands_code());
}

/// Открытая заявка и работа из неё сходятся (порядок планирования), а исход
/// «стала работой» на эту работу — тоже.
#[test]
fn an_open_intake_and_its_request_work_reconcile() {
    let w = work("w-001", request("i-001"));
    let open = intake("i-001", IntakeOutcome::Open);
    assert!(intakes_reconciled(&[&open], &[&w]));
    let became = intake(
        "i-001",
        IntakeOutcome::BecameWork(WorkRef::__from_scan("w-001")),
    );
    assert!(intakes_reconciled(&[&became], &[&w]));
}

/// «Стала работой» на работу с чужим происхождением или на другую заявку — не
/// сходится; на несуществующую работу тоже.
#[test]
fn became_work_needs_the_request_origin_of_that_intake() {
    let became = intake(
        "i-001",
        IntakeOutcome::BecameWork(WorkRef::__from_scan("w-001")),
    );
    let toil = work(
        "w-001",
        WorkOrigin::Toil {
            justification: NonEmptyStr::new("рутина"),
        },
    );
    assert!(!intakes_reconciled(&[&became], &[&toil]));
    let other = work("w-001", request("i-002"));
    let twin = intake("i-002", IntakeOutcome::Open);
    assert!(!intakes_reconciled(&[&became, &twin], &[&other]));
    assert!(!intakes_reconciled(&[&became], &[]));
}

/// Работа Request при отклонённой или решённой решением заявке не сходится.
#[test]
fn a_request_work_disagrees_with_a_closed_other_outcome() {
    let w = work("w-001", request("i-001"));
    let rejected = intake(
        "i-001",
        IntakeOutcome::Rejected {
            reason: NonEmptyStr::new("вне охвата"),
        },
    );
    assert!(!intakes_reconciled(&[&rejected], &[&w]));
    let decided = intake(
        "i-001",
        IntakeOutcome::DecidedBy(AdrRef::__from_scan("adr-2026-001")),
    );
    assert!(!intakes_reconciled(&[&decided], &[&w]));
    let elsewhere = intake(
        "i-001",
        IntakeOutcome::BecameWork(WorkRef::__from_scan("w-002")),
    );
    assert!(!intakes_reconciled(&[&elsewhere], &[&w]));
}

/// Заявки без работ и работы без заявок сходятся: сверка касается только
/// связанных.
#[test]
fn unlinked_records_reconcile() {
    let decided = intake(
        "i-001",
        IntakeOutcome::DecidedBy(AdrRef::__from_scan("adr-2026-001")),
    );
    let toil = work(
        "w-001",
        WorkOrigin::Toil {
            justification: NonEmptyStr::new("рутина"),
        },
    );
    assert!(intakes_reconciled(&[&decided], &[&toil]));
}

fn answers() -> [KnowledgeRef; 3] {
    [
        KnowledgeRef::Adr(AdrRef::__from_scan("adr-2026-001")),
        KnowledgeRef::Rfc(RfcRef::__from_scan("rfc-2026-001")),
        KnowledgeRef::Invariant(InvariantRef::__from_scan("i-held")),
    ]
}

fn noted() -> IntakeOutcome {
    IntakeOutcome::Noted {
        reason: NonEmptyStr::new("действий не нужно"),
    }
}

/// Запись знания отдаёт slug своего вида: ответ называет, чем он дан.
#[test]
fn a_knowledge_ref_exposes_the_slug_of_its_kind() {
    let slugs = answers().map(KnowledgeRef::as_str);
    assert_eq!(slugs, ["adr-2026-001", "rfc-2026-001", "i-held"]);
}

/// Отвеченная заявка (любой записью знания) и принятое к сведению наблюдение
/// с работой Request не сходятся — как решённая решением; без связи — сходятся.
#[test]
fn answered_and_noted_never_match_a_request_work() {
    let w = work("w-001", request("i-001"));
    let toil = work(
        "w-001",
        WorkOrigin::Toil {
            justification: NonEmptyStr::new("рутина"),
        },
    );
    for by in answers() {
        let answered = intake("i-001", IntakeOutcome::Answered { by });
        assert!(!intakes_reconciled(&[&answered], &[&w]), "{by:?}");
        assert!(intakes_reconciled(&[&answered], &[&toil]), "{by:?}");
    }
    let seen = intake_of("i-001", IntakeKind::Observation, noted());
    assert!(!intakes_reconciled(&[&seen], &[&w]));
    assert!(intakes_reconciled(&[&seen], &[&toil]));
}

/// «Принято к сведению» записывается только у наблюдения: у остальных видов
/// запись не собирается (в `const`-контексте — ошибка вычисления, здесь —
/// паника с тем же сообщением).
#[test]
fn noted_is_recorded_only_for_an_observation() {
    let seen = intake_of("i-001", IntakeKind::Observation, noted());
    assert_eq!(seen.outcome, noted());
    for kind in [
        IntakeKind::Request,
        IntakeKind::Question,
        IntakeKind::Proposal,
    ] {
        let attempt = std::panic::catch_unwind(|| {
            Intake::__record(
                "i-001",
                NonEmptyStr::new("Нужен экспорт"),
                kind,
                NonEmptyStr::new("пилот nerpa"),
                AdmissionRef::__from_scan("a-maintainer"),
                CalendarDate::new(2026, 10, 1),
                CalendarDate::new(2026, 10, 15),
                noted(),
                Some("текст"),
            )
        });
        let message = *attempt
            .expect_err("Noted принят")
            .downcast::<&str>()
            .unwrap();
        assert!(message.contains("Noted"), "{kind:?}: {message}");
        assert!(message.contains("Observation"), "{kind:?}: {message}");
    }
}

/// Ответ записью знания допустим у любого вида.
#[test]
fn answered_is_recorded_for_every_kind() {
    for kind in [
        IntakeKind::Request,
        IntakeKind::Question,
        IntakeKind::Observation,
        IntakeKind::Proposal,
    ] {
        for by in answers() {
            let record = Intake::__record(
                "i-001",
                NonEmptyStr::new("Нужен экспорт"),
                kind,
                NonEmptyStr::new("пилот nerpa"),
                AdmissionRef::__from_scan("a-maintainer"),
                CalendarDate::new(2026, 10, 1),
                CalendarDate::new(2026, 10, 15),
                IntakeOutcome::Answered { by },
                Some("текст"),
            );
            assert_eq!(record.outcome, IntakeOutcome::Answered { by });
        }
    }
}
