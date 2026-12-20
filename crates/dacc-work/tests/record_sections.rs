//! Форма записей слоя работы (ADR-2026-076): обязательные поля пишутся в
//! литерале, необязательные — отдельной секцией после `;`, и запись без секции
//! собирается как прежде. Каждый макрос со структурным литералом принимает
//! пять написаний — без `;`, с хвостовой запятой, с пустой секцией, с запятой
//! перед `;` и с запятой после секции — и несёт структуру необязательных полей.

use dacc_core::{BlastRadius, MemberRef, NonEmptyStr, RfcRef, SliceRef, ThrustRef};
use dacc_work::{Discharge, Identity, Level, Rating, Rights, RulesEntry, WorkOrigin};

dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }

/// Пять написаний записи одним макросом: модуль на написание, в каждом
/// статическая запись `$record`; тест сверяет, что все пять дают одну запись и
/// что секция необязательных полей — `$optional` — на месте.
macro_rules! forms {
    ($name:ident, $macro:ident, $record:ident, $optional:ident, $id:literal,
     [$($field:ident : $value:expr),* $(,)?]) => {
        mod $name {
            use super::*;

            mod plain {
                use super::*;
                dacc_work::$macro!($id, $($field: $value),*);
            }
            mod trailing_comma {
                use super::*;
                dacc_work::$macro!($id, $($field: $value,)*);
            }
            mod empty_section {
                use super::*;
                dacc_work::$macro!($id, $($field: $value),*;);
            }
            mod comma_before_section {
                use super::*;
                dacc_work::$macro!($id, $($field: $value,)*;);
            }
            mod comma_after_section {
                use super::*;
                dacc_work::$macro!($id, $($field: $value),*;,);
            }

            #[test]
            fn every_form_builds_the_record_with_its_optional_section() {
                let records: [&'static dacc_work::$optional; 5] = [
                    &plain::$record.optional,
                    &trailing_comma::$record.optional,
                    &empty_section::$record.optional,
                    &comma_before_section::$record.optional,
                    &comma_after_section::$record.optional,
                ];
                let ids = [
                    plain::$record.id,
                    trailing_comma::$record.id,
                    empty_section::$record.id,
                    comma_before_section::$record.id,
                    comma_after_section::$record.id,
                ];
                assert_eq!(ids, [$id; 5]);
                for optional in records {
                    assert_eq!(
                        format!("{optional:?}"),
                        format!("{:?}", dacc_work::$optional::NONE)
                    );
                }
            }
        }
    };
}

forms!(thrust, thrust, THRUST, ThrustOptional, "t-form",
    [title: NonEmptyStr::new("направление"), outcome: NonEmptyStr::new("исход")]);
forms!(slice, slice, SLICE, SliceOptional, "s-form",
    [title: NonEmptyStr::new("срез"), thrust: ThrustRef::__from_scan("t-form"), outcome: NonEmptyStr::new("исход"),
     specification: RfcRef::__from_scan("rfc-form"), max_radius: BlastRadius::Crate]);
forms!(work, work, WORK, WorkItemOptional, "w-form",
    [title: NonEmptyStr::new("работа"), slice: SliceRef::__from_scan("s-form"),
     origin: WorkOrigin::Toil { justification: NonEmptyStr::new("рутина") },
     taxon: dacc_core::taxon!(Subsystem, Core), radius: BlastRadius::Local, outcome: NonEmptyStr::new("готово")]);
forms!(obligation, obligation, OBLIGATION, ObligationOptional, "o-form",
    [title: NonEmptyStr::new("обязательство"), discharge: Discharge::Obligation,
     criteria: dacc_core::nonempty_str!["мера названа"]]);
forms!(limitation, limitation, LIMITATION, LimitationOptional, "l-form",
    [title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение")]);
forms!(upgrade, upgrade, UPGRADE, UpgradeOptional, "u-form",
    [from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"), subject: NonEmptyStr::new("что изменилось"), how: NonEmptyStr::new("что сделать")]);
forms!(level, level, LEVEL, ConformanceOptional, "level-form",
    [subsystem: dacc_core::taxon!(Subsystem, Core), level: Level::L2]);
forms!(admission, admission, ADMISSION, AdmissionProfileOptional, "a-form",
    [identity: Identity::Human { name: NonEmptyStr::new("человек") },
     rights: Rights { authorship: true, landing: false, irreversible: false, loosen: false }]);
forms!(component, component, COMPONENT, ComponentOptional, "c-form",
    [member: MemberRef::__from_scan("dacc-core"), subsystem: dacc_core::taxon!(Subsystem, Core),
     owner: dacc_core::taxon!(Team, Core), rules: RulesEntry::Macro]);
forms!(third_party, third_party, THIRD_PARTY, ThirdPartyOptional, "tp-form",
    [title: NonEmptyStr::new("пакет"), package: NonEmptyStr::new("form"), in_product: Rating::Yes,
     attack_surface: Rating::No, security_function: Rating::Indirect,
     rationale: NonEmptyStr::new("зачем")]);

/// Поле `action` записи upgrade! (работа w-upgrade-action): секция после `;`
/// впервые несёт живое поле. Запись без секции — `Unmarked`, с секцией — названное
/// значение, и оно доходит до записи.
mod upgrade_action {
    use dacc_core::NonEmptyStr;
    use dacc_work::UpgradeAction;

    mod without_section {
        use super::*;
        dacc_work::upgrade!("u-act-none-section",
            from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
            subject: NonEmptyStr::new("что изменилось"), how: NonEmptyStr::new("что сделать"));
    }
    mod none {
        use super::*;
        dacc_work::upgrade!("u-act-none",
            from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
            subject: NonEmptyStr::new("что изменилось"), how: NonEmptyStr::new("что сделать");
            action: UpgradeAction::None);
    }
    mod required {
        use super::*;
        dacc_work::upgrade!("u-act-required",
            from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
            subject: NonEmptyStr::new("что изменилось"), how: NonEmptyStr::new("что сделать");
            action: UpgradeAction::Required,);
    }
    mod unmarked {
        use super::*;
        dacc_work::upgrade!("u-act-unmarked",
            from: NonEmptyStr::new("1.0.0"), to: NonEmptyStr::new("1.1.0"),
            subject: NonEmptyStr::new("что изменилось"), how: NonEmptyStr::new("что сделать");
            action: UpgradeAction::Unmarked);
    }

    #[test]
    fn the_value_reaches_the_record_and_a_record_without_it_is_unmarked() {
        assert_eq!(
            without_section::UPGRADE.optional.action,
            UpgradeAction::Unmarked
        );
        assert_eq!(none::UPGRADE.optional.action, UpgradeAction::None);
        assert_eq!(required::UPGRADE.optional.action, UpgradeAction::Required);
        assert_eq!(unmarked::UPGRADE.optional.action, UpgradeAction::Unmarked);
        assert_eq!(
            dacc_work::UpgradeOptional::NONE.action,
            UpgradeAction::Unmarked
        );
    }

    /// Три значения различимы: запись, где делать нечего, не равна ни обязательной,
    /// ни незамеченной.
    #[test]
    fn the_three_values_differ() {
        let all = [
            UpgradeAction::Required,
            UpgradeAction::None,
            UpgradeAction::Unmarked,
        ];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                assert_eq!(i == j, a == b, "{a:?} {b:?}");
            }
        }
    }
}

/// Поле `status` записи `limitation!` (ADR-2026-078, работа
/// w-1-1-0-limitation-status): жизненный цикл в секции после `;`. Запись без
/// секции живая, принятая несёт причину, снятая — работу, и значения доходят
/// до записи в любом из написаний секции.
mod limitation_status {
    use dacc_core::{NonEmptyStr, WorkRef};
    use dacc_work::LimitationStatus;

    mod without_section {
        use super::*;
        dacc_work::limitation!("l-acc-none",
            title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение"));
    }
    mod with_reason {
        use super::*;
        dacc_work::limitation!("l-acc-reason",
            title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Accepted(NonEmptyStr::new("не чиним: цена выше пользы")));
    }
    mod with_reason_and_comma {
        use super::*;
        dacc_work::limitation!("l-acc-comma",
            title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Accepted(NonEmptyStr::new("причина")),);
    }
    mod explicit_live {
        use super::*;
        dacc_work::limitation!("l-acc-explicit",
            title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Live);
    }
    mod resolved {
        use super::*;
        dacc_work::limitation!("l-acc-resolved",
            title: NonEmptyStr::new("ограничение"), violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Resolved(WorkRef::__from_scan("w-fix")));
    }

    #[test]
    fn the_status_reaches_the_record_and_a_record_without_it_is_live() {
        assert_eq!(
            without_section::LIMITATION.optional.status,
            LimitationStatus::Live
        );
        assert_eq!(
            explicit_live::LIMITATION.optional.status,
            LimitationStatus::Live
        );
        assert_eq!(
            with_reason::LIMITATION.optional.status,
            LimitationStatus::Accepted(NonEmptyStr::new("не чиним: цена выше пользы"))
        );
        assert_eq!(
            with_reason_and_comma::LIMITATION.optional.status,
            LimitationStatus::Accepted(NonEmptyStr::new("причина"))
        );
        assert_eq!(
            resolved::LIMITATION.optional.status,
            LimitationStatus::Resolved(WorkRef::__from_scan("w-fix"))
        );
        assert_eq!(
            dacc_work::LimitationOptional::NONE.status,
            LimitationStatus::Live
        );
    }
}
