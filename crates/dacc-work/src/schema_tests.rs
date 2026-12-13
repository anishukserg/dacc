//! Тесты схемы работы: записи, происхождения и const-правила.

mod cases {
    use super::super::*;
    use crate::consistency::*;
    use crate::optional::LimitationStatus;
    use dacc_core::{BlastRadius, NonEmptyStr, SliceRef, WorkRef};

    dacc_core::declare_taxonomy! { Subsystem => [Core] }

    /// Решение 35: обязательство — отдельная запись, погашение — происхождение
    /// работы, которое приземляет код.
    #[test]
    fn obligation_record_and_origin() {
        let obligation = Obligation {
            id: "o-fix-x",
            title: NonEmptyStr::new("Перейти на …"),
            discharge: Discharge::Obligation,
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        assert_eq!(obligation.id, "o-fix-x");
        assert!(matches!(obligation.discharge, Discharge::Obligation));
        assert_eq!(
            obligation
                .criteria
                .iter()
                .map(NonEmptyStr::as_str)
                .collect::<Vec<_>>(),
            ["названа мера решения"]
        );

        let origin = WorkOrigin::Obligation(ObligationRef::__from_scan("o-fix-x"));
        assert!(origin.lands_code());
    }

    /// Решение 35, работа w-land-atomic-discharge: обязательство погашено
    /// не брошенной работой — запланированной, начатой или приземлённой;
    /// брошенная работа обязательство не погашает.
    #[test]
    fn obligations_are_redeemed_by_a_not_abandoned_work() {
        let obligation = Obligation {
            id: "o-fix-x",
            title: NonEmptyStr::new("Перейти на …"),
            discharge: Discharge::Obligation,
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        let work = WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("Погасить o-fix-x"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Obligation(ObligationRef::__from_scan("o-fix-x")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };

        let obligations = [&obligation];
        let work = [&work];

        let landed = [(WorkRef::__from_scan("w-001"), WorkState::Landed)];
        assert!(obligations_redeemed(&obligations, &work, &landed));

        let planned = [(WorkRef::__from_scan("w-001"), WorkState::Planned)];
        assert!(obligations_redeemed(&obligations, &work, &planned));

        let abandoned = [(WorkRef::__from_scan("w-001"), WorkState::Abandoned)];
        assert!(!obligations_redeemed(&obligations, &work, &abandoned));
    }

    /// Поиск состояния по идентификатору закрыт: неизвестный идентификатор не
    /// считается «не брошенным». Работа, чей литерал разошёлся с именем файла,
    /// не может исполнять норму или обязательство, будучи брошенной.
    #[test]
    fn an_unknown_work_id_is_not_a_live_executor() {
        let known = [(WorkRef::__from_scan("w-001"), WorkState::Landed)];
        assert!(not_abandoned("w-001", &known));
        assert!(!not_abandoned("w-002", &known));
        assert!(!not_abandoned("w-001", &[]));

        let obligation = Obligation {
            id: "o-fix-x",
            title: NonEmptyStr::new("Перейти на …"),
            discharge: Discharge::Obligation,
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        let work = WorkItem {
            id: "w-002",
            title: NonEmptyStr::new("Погасить o-fix-x"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Obligation(ObligationRef::__from_scan("o-fix-x")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        assert!(!obligations_redeemed(&[&obligation], &[&work], &known));
    }

    /// Работа w-discharge-predicate: обязательство погашается не только работой
    /// WorkOrigin::Obligation, но и приземлённой работой, реализующей решение
    /// или спецификацию, которую называет предикат Discharge.
    #[test]
    fn obligations_are_redeemed_by_decision_and_specification() {
        let by_decision = Obligation {
            id: "o-fix-x",
            title: NonEmptyStr::new("Перейти на …"),
            discharge: Discharge::Decision(AdrRef::__from_scan("adr-2026-001")),
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        let by_specification = Obligation {
            id: "o-fix-y",
            title: NonEmptyStr::new("Другая норма"),
            discharge: Discharge::Specification(RfcRef::__from_scan("rfc-2026-002")),
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        let decision_work = WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("Реализовать решение"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Decision(AdrRef::__from_scan("adr-2026-001")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        let specification_work = WorkItem {
            id: "w-002",
            title: NonEmptyStr::new("Реализовать спецификацию"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Specification(RfcRef::__from_scan("rfc-2026-002")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };

        let obligations = [&by_decision, &by_specification];
        let work = [&decision_work, &specification_work];
        let landed = [
            (WorkRef::__from_scan("w-001"), WorkState::Landed),
            (WorkRef::__from_scan("w-002"), WorkState::Landed),
        ];
        assert!(obligations_redeemed(&obligations, &work, &landed));

        let abandoned = [
            (WorkRef::__from_scan("w-001"), WorkState::Abandoned),
            (WorkRef::__from_scan("w-002"), WorkState::Abandoned),
        ];
        assert!(!obligations_redeemed(&obligations, &work, &abandoned));
    }

    /// Обратная сверка (w-obligation-gate-both-ways): документ с
    /// introduces_norm: true обязан иметь исполнителя или обязательство.
    #[test]
    fn norms_are_reconciled_by_an_executor_or_an_obligation() {
        let adrs = [("adr-2026-001", true)];
        let rfcs: [(&str, bool); 0] = [];
        let work = WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("Реализовать решение"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Decision(AdrRef::__from_scan("adr-2026-001")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        let work = [&work];

        // Приземлённая работа Decision — исполнитель есть.
        let landed = [(WorkRef::__from_scan("w-001"), WorkState::Landed)];
        assert!(norms_reconciled(&adrs, &rfcs, &[], &work, &landed));

        // Запланированная работа — исполнитель есть (не брошена).
        let planned = [(WorkRef::__from_scan("w-001"), WorkState::Planned)];
        assert!(norms_reconciled(&adrs, &rfcs, &[], &work, &planned));

        // Брошенная работа — исполнителя нет.
        let abandoned = [(WorkRef::__from_scan("w-001"), WorkState::Abandoned)];
        assert!(!norms_reconciled(&adrs, &rfcs, &[], &work, &abandoned));

        // Обязательство с Discharge::Decision — тоже исполнитель.
        let obligation = Obligation {
            id: "o-fix-x",
            title: NonEmptyStr::new("Норма без исполнителя"),
            discharge: Discharge::Decision(AdrRef::__from_scan("adr-2026-001")),
            criteria: dacc_core::nonempty_str!["названа мера решения"],
            optional: ObligationOptional::NONE,
        };
        let obligations = [&obligation];
        assert!(norms_reconciled(
            &adrs,
            &rfcs,
            &obligations,
            &work,
            &abandoned
        ));

        // Норма без маркера (false) сверки не требует.
        let no_norm = [("adr-2026-001", false)];
        assert!(norms_reconciled(&no_norm, &rfcs, &[], &work, &abandoned));
    }

    /// Ограничение объявлено работой с происхождением Divergence, ссылающейся
    /// на него путём; работа иного происхождения ограничение не объявляет.
    #[test]
    fn limitations_are_declared_by_a_divergence_work() {
        let limitation = Limitation {
            id: "l-fix-x",
            title: NonEmptyStr::new("Ограничение"),
            violated: NonEmptyStr::new("фактическое расходится с заявленным"),
            optional: LimitationOptional::NONE,
        };
        let declaring = WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("Объявить ограничение"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Divergence {
                specification: RfcRef::__from_scan("rfc-2026-002"),
                limitation: LimitationRef::__from_scan("l-fix-x"),
            },
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };

        let limitations = [&limitation];
        assert!(limitations_declared(&limitations, &[&declaring]));

        let other = WorkItem {
            id: "w-002",
            title: NonEmptyStr::new("Другая работа"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Toil {
                justification: NonEmptyStr::new("рутина"),
            },
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        assert!(!limitations_declared(&limitations, &[&other]));
    }

    fn limitation(id: &'static str, status: LimitationStatus) -> Limitation {
        Limitation {
            id,
            title: NonEmptyStr::new("Ограничение"),
            violated: NonEmptyStr::new("фактическое расходится с заявленным"),
            optional: LimitationOptional { status },
        }
    }

    fn divergence(id: &'static str, limitation: &'static str) -> WorkItem {
        WorkItem {
            id,
            title: NonEmptyStr::new("Работа Divergence"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Divergence {
                specification: RfcRef::__from_scan("rfc-2026-002"),
                limitation: LimitationRef::__from_scan(limitation),
            },
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        }
    }

    /// ADR-2026-078: живое ограничение требует работы Divergence, а принятое и
    /// снятое — нет; умолчание записи — Live.
    #[test]
    fn an_accepted_or_resolved_limitation_needs_no_divergence_work() {
        let accepted = limitation(
            "l-fix-x",
            LimitationStatus::Accepted(NonEmptyStr::new("не чиним")),
        );
        let resolved = limitation(
            "l-fix-z",
            LimitationStatus::Resolved(WorkRef::__from_scan("w-009")),
        );
        let plain = limitation("l-fix-y", LimitationStatus::Live);
        assert_eq!(LimitationOptional::NONE.status, LimitationStatus::Live);
        assert!(limitations_declared(&[&accepted, &resolved], &[]));
        assert!(!limitations_declared(&[&plain], &[]));
        // Принятое рядом с живым не прячет живое.
        assert!(!limitations_declared(&[&accepted, &plain], &[]));
        assert!(limitations_declared(
            &[&accepted, &plain],
            &[&divergence("w-001", "l-fix-y")]
        ));
    }

    /// ADR-2026-078: принятое ограничение, на которое ссылается живая работа Divergence, — два
    /// состояния одной записи; снятая работа принятию не мешает, живое и снятое сверка не
    /// касается, а ссылка на другое ограничение принятого не касается.
    #[test]
    fn an_accepted_limitation_is_not_claimed_by_a_live_divergence_work() {
        let accepted = limitation(
            "l-fix-x",
            LimitationStatus::Accepted(NonEmptyStr::new("не чиним")),
        );
        let plain = limitation("l-fix-y", LimitationStatus::Live);
        let claims_accepted = divergence("w-001", "l-fix-x");
        let claims_plain = divergence("w-002", "l-fix-y");
        let works = [&claims_accepted, &claims_plain];
        let states = |first, second| {
            [
                (WorkRef::__from_scan("w-001"), first),
                (WorkRef::__from_scan("w-002"), second),
            ]
        };
        assert!(accepted_limitation_unclaimed(&accepted, &[], &[]));
        for live in [
            WorkState::Planned,
            WorkState::Started,
            WorkState::Landed,
            WorkState::LandedFromHistory,
        ] {
            assert!(
                !accepted_limitation_unclaimed(
                    &accepted,
                    &works,
                    &states(live, WorkState::Planned)
                ),
                "{live:?}"
            );
        }
        // Снятая работа принятию не мешает, а работа на другое ограничение — тем более.
        let abandoned = states(WorkState::Abandoned, WorkState::Planned);
        assert!(accepted_limitation_unclaimed(&accepted, &works, &abandoned));
        let other = states(WorkState::Planned, WorkState::Started);
        assert!(!accepted_limitation_unclaimed(&accepted, &works, &other));
        assert!(accepted_limitation_unclaimed(
            &accepted,
            &[&claims_plain],
            &other
        ));
        // Живое и снятое ограничение сверка не касается, какая бы работа ни ссылалась.
        assert!(accepted_limitation_unclaimed(&plain, &works, &other));
        assert!(accepted_limitation_unclaimed(&plain, &works, &abandoned));
        let resolved = limitation(
            "l-fix-z",
            LimitationStatus::Resolved(WorkRef::__from_scan("w-001")),
        );
        assert!(accepted_limitation_unclaimed(&resolved, &works, &other));
    }

    /// Defect не ссылается на ограничение: он не объявляет ни одного, а радиус
    /// выше Local ему доступен (потолок только у Toil).
    #[test]
    fn a_defect_work_declares_no_limitation() {
        let limitation = Limitation {
            id: "l-fix-x",
            title: NonEmptyStr::new("Ограничение"),
            violated: NonEmptyStr::new("фактическое расходится с заявленным"),
            optional: LimitationOptional::NONE,
        };
        let defect = WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("Починка дефекта"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Defect {
                specification: RfcRef::__from_scan("rfc-2026-002"),
                violated: NonEmptyStr::new("обещание нарушено"),
            },
            taxon: Subsystem::Core,
            radius: BlastRadius::Crate,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        assert!(!limitations_declared(&[&limitation], &[&defect]));
        assert!(limitations_declared(&[], &[&defect]));
        assert!(toil_within_local_radius(&defect));
        assert!(defect.origin.lands_code());
    }

    /// Рутина не может объявить радиус выше Local: правило выражает тип, а
    /// проверяет его компилятор. Не-Toil происхождение радиус не ограничивает.
    #[test]
    fn toil_is_capped_at_local_radius() {
        let toil = |radius| WorkItem {
            id: "w-001",
            title: NonEmptyStr::new("рутина"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Toil {
                justification: NonEmptyStr::new("рутина"),
            },
            taxon: Subsystem::Core,
            radius,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        assert!(toil_within_local_radius(&toil(BlastRadius::Local)));
        assert!(!toil_within_local_radius(&toil(BlastRadius::Crate)));

        let decision = WorkItem {
            id: "w-002",
            title: NonEmptyStr::new("решение"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Decision(AdrRef::__from_scan("adr-2026-001")),
            taxon: Subsystem::Core,
            radius: BlastRadius::Crate,
            outcome: NonEmptyStr::new("готово"),
            optional: WorkItemOptional::NONE,
        };
        assert!(toil_within_local_radius(&decision));
    }

    /// Имя состояния — часть вывода и обещание внешнему коду: каждый вариант
    /// назван, `LandedFromHistory` называется как `Landed`.
    #[test]
    fn every_state_has_its_name() {
        for (state, name) in [
            (WorkState::Planned, "planned"),
            (WorkState::Started, "started"),
            (WorkState::Landed, "landed"),
            (WorkState::LandedFromHistory, "landed"),
            (WorkState::Abandoned, "abandoned"),
        ] {
            assert_eq!(state.name(), name);
        }
    }
}
