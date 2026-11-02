//! Фасад — единственная зависимость потребителя (решение 36): каждое имя
//! публичной схемы и каждый макрос доступны как `dacc::…`. Тест называет их
//! все; пропущенное имя — ошибка компиляции, то есть красный тест.

// Таксономия подсистем для записи уровня: ось объявляет потребитель.
dacc::declare_taxonomy! { Subsystem => [Demo] }

/// Записи слоя знания: макросы регистрации доступны через фасад.
mod knowledge {
    use dacc::{AnchorId, NonEmptyStr};

    dacc::guarantee!("g-demo",
        promise: NonEmptyStr::new("обещание"),
        attack: AnchorId::__from_scan("demo-attack"),
        control: AnchorId::__from_scan("demo-control"),
    );

    pub fn names() -> (&'static str, &'static str) {
        let _: &dacc::Guarantee = &GUARANTEE;
        (GUARANTEE.id(), GUARANTEE.promise().as_str())
    }
}

/// Записи слоя работы: ограничение, обновление, уровень и допуск.
mod work_layer {
    use super::Subsystem;
    use dacc::{
        taxon, AdmissionProfile, Conformance, Identity, Level, Limitation, NonEmptyStr, Rights,
        Upgrade,
    };

    dacc::limitation!("l-demo",
        title: NonEmptyStr::new("ограничение"),
        violated: NonEmptyStr::new("расхождение"),
    );
    dacc::upgrade!("u-demo",
        from: NonEmptyStr::new("0.6.0"),
        to: NonEmptyStr::new("0.7.0"),
        subject: NonEmptyStr::new("что изменилось"),
        how: NonEmptyStr::new("что сделать"),
    );
    dacc::level!("level-demo",
        subsystem: taxon!(Subsystem, Demo),
        level: Level::L2,
    );
    dacc::admission!("a-demo",
        identity: Identity::Human { name: NonEmptyStr::new("Иван") },
        rights: Rights { authorship: true, landing: false, irreversible: false, loosen: false },
    );

    pub fn records() -> (
        &'static Limitation,
        &'static Upgrade,
        &'static Conformance,
        &'static AdmissionProfile,
    ) {
        (&LIMITATION, &UPGRADE, &LEVEL, &ADMISSION)
    }
}

#[test]
fn facade_names_every_schema_type_and_macro() {
    assert_eq!(knowledge::names(), ("g-demo", "обещание"));
    let (limitation, upgrade, level, admission) = work_layer::records();
    assert_eq!(limitation.id, "l-demo");
    assert_eq!(upgrade.to.as_str(), "0.7.0");
    assert_eq!(level.level, dacc::Level::L2);
    assert!(admission.rights.authorship);
}

/// Остальные имена слоя работы, которых не было на фасаде.
#[test]
fn facade_names_remaining_work_items() {
    let _: Option<dacc::Discharge> = None;
    let _ = dacc::limitations_declared;
    let _ = dacc::norms_reconciled;
}

/// Ссылочные типы слоя работы и знания, включая ранее отсутствовавшие.
#[test]
fn facade_names_every_ref_with_an_accessor() {
    assert_eq!(dacc::LimitationRef::__from_scan("l-a").as_str(), "l-a");
    assert_eq!(dacc::UpgradeRef::__from_scan("u-a").as_str(), "u-a");
    assert_eq!(dacc::GuaranteeRef::__from_scan("g-a").as_str(), "g-a");
    assert_eq!(dacc::LevelRef::__from_scan("level-a").as_str(), "level-a");
    assert_eq!(dacc::AdmissionRef::__from_scan("a-a").as_str(), "a-a");
}

/// Порождение реестра доступно build.rs потребителя через фасад.
#[test]
fn facade_names_the_registry_emitters() {
    let _ = dacc::emit_registry;
    let _ = dacc::emit_spec_refs;
}

/// Макросы ядра раскрываются без прямых зависимостей на dacc-core: `$crate`
/// указывает на исходный крейт и без записи в манифесте потребителя.
#[test]
fn facade_core_macros_expand_without_direct_dependencies() {
    let list = dacc::nonempty_str!["a", "b"];
    assert_eq!(list.iter().count(), 2);
    dacc::assure!(list.iter().count() == 2);
}

/// Структуры необязательных полей записей: все тринадцать названы через фасад.
/// Запись, собранная литералом структуры, а не макросом, дописывает поле
/// `optional` с `<Имя>Optional::NONE` (запись upgrade u-1-1-0-record-form), и
/// проекту, у которого единственная зависимость — фасад, это имя нужно.
#[test]
fn facade_names_every_optional_section() {
    let sections = [
        format!("{:?}", dacc::ThrustOptional::NONE),
        format!("{:?}", dacc::SliceOptional::NONE),
        format!("{:?}", dacc::WorkItemOptional::NONE),
        format!("{:?}", dacc::ObligationOptional::NONE),
        format!("{:?}", dacc::LimitationOptional::NONE),
        format!("{:?}", dacc::UpgradeOptional::NONE),
        format!("{:?}", dacc::ConformanceOptional::NONE),
        format!("{:?}", dacc::AdmissionProfileOptional::NONE),
        format!("{:?}", dacc::ComponentOptional::NONE),
        format!("{:?}", dacc::ArchitectureDecisionOptional::NONE),
        format!("{:?}", dacc::DomainSpecificationOptional::NONE),
        format!("{:?}", dacc::InvariantOptional::NONE),
        format!("{:?}", dacc::ReviewOptional::NONE),
    ];
    assert_eq!(sections.len(), 13);
    let literal = dacc::Limitation {
        id: "l-literal",
        title: dacc::NonEmptyStr::new("ограничение"),
        violated: dacc::NonEmptyStr::new("расхождение"),
        optional: dacc::LimitationOptional::NONE,
    };
    assert_eq!(literal.id, "l-literal");
}

/// Секция после `;` принимается макросами через фасад: пустая и запись без неё.
mod optional_section {
    use dacc::NonEmptyStr;

    dacc::limitation!("l-section",
        title: NonEmptyStr::new("ограничение"),
        violated: NonEmptyStr::new("расхождение");
    );

    pub fn id() -> &'static str {
        LIMITATION.id
    }
}

#[test]
fn facade_macros_accept_the_optional_section() {
    assert_eq!(optional_section::id(), "l-section");
}
