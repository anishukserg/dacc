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

    pub(crate) fn names() -> (&'static str, &'static str) {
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

    pub(crate) fn records() -> (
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

/// Действие записи upgrade (работа w-upgrade-action): перечисление названо на
/// фасаде, и секция после `;` пишется через фасадный макрос.
#[test]
fn facade_names_the_upgrade_action() {
    use dacc::{NonEmptyStr, UpgradeAction};

    mod marked {
        use dacc::{NonEmptyStr, UpgradeAction};
        dacc::upgrade!("u-marked",
            from: NonEmptyStr::new("1.0.0"),
            to: NonEmptyStr::new("1.1.0"),
            subject: NonEmptyStr::new("что изменилось"),
            how: NonEmptyStr::new("что сделать");
            action: UpgradeAction::None);
    }
    assert_eq!(marked::UPGRADE.optional.action, UpgradeAction::None);
    assert_eq!(dacc::UpgradeOptional::NONE.action, UpgradeAction::Unmarked);
    assert_eq!(NonEmptyStr::new("x").as_str(), "x");
}

/// Остальные имена слоя работы, которых не было на фасаде.
#[test]
fn facade_names_remaining_work_items() {
    let _: Option<dacc::Discharge> = None;
    let _ = dacc::limitations_declared;
    let _ = dacc::accepted_limitation_unclaimed;
    let _ = dacc::limitation_lifecycle;
    let _: Option<dacc::LimitationLifecycle> = None;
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
    assert_eq!(dacc::ThirdPartyRef::__from_scan("tp-a").as_str(), "tp-a");
}

/// Запись `third_party!` (работа w-component-direct-deps) в форме, которую предлагает шаг
/// обновления 1.2.0: `dacc::third_party!` без прямой зависимости от слоя работы.
mod third_party_record {
    use dacc::NonEmptyStr;

    dacc::third_party!("tp-chrono",
        title: NonEmptyStr::new("даты и время"),
        package: NonEmptyStr::new("chrono"),
        in_product: dacc::Rating::Yes,
        attack_surface: dacc::Rating::No,
        security_function: dacc::Rating::Indirect,
        rationale: NonEmptyStr::new("разбор дат"),
    );

    #[test]
    fn facade_form_of_a_third_party_record_builds() {
        let record: &dacc::ThirdParty = &THIRD_PARTY;
        assert_eq!(record.id, "tp-chrono");
        assert_eq!(record.package.as_str(), "chrono");
        assert_eq!(record.in_product, dacc::Rating::Yes);
        assert_eq!(record.attack_surface, dacc::Rating::No);
        assert_eq!(record.security_function, dacc::Rating::Indirect);
        assert_eq!(record.rationale.as_str(), "разбор дат");
    }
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

/// Структуры необязательных полей записей: все четырнадцать названы через фасад.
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
        format!("{:?}", dacc::ThirdPartyOptional::NONE),
        format!("{:?}", dacc::ArchitectureDecisionOptional::NONE),
        format!("{:?}", dacc::DomainSpecificationOptional::NONE),
        format!("{:?}", dacc::InvariantOptional::NONE),
        format!("{:?}", dacc::ReviewOptional::NONE),
    ];
    assert_eq!(sections.len(), 14);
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

    pub(crate) fn id() -> &'static str {
        LIMITATION.id
    }
}

#[test]
fn facade_macros_accept_the_optional_section() {
    assert_eq!(optional_section::id(), "l-section");
}

/// Статус ограничения (ADR-2026-078) пишется через фасад и доходит до записи:
/// принятая причина и снятая работа различимы, без секции — живое.
mod status_section {
    mod accepted {
        use dacc::{LimitationStatus, NonEmptyStr};

        dacc::limitation!("l-accepted",
            title: NonEmptyStr::new("ограничение"),
            violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Accepted(NonEmptyStr::new("не чиним")));

        pub(crate) fn reason() -> Option<&'static str> {
            if let LimitationStatus::Accepted(reason) = LIMITATION.optional.status {
                Some(reason.as_str())
            } else {
                None
            }
        }
    }

    mod resolved {
        use dacc::{LimitationStatus, NonEmptyStr, WorkRef};

        dacc::limitation!("l-resolved",
            title: NonEmptyStr::new("ограничение"),
            violated: NonEmptyStr::new("расхождение");
            status: LimitationStatus::Resolved(WorkRef::__from_scan("w-fix")));

        pub(crate) fn work() -> Option<&'static str> {
            if let LimitationStatus::Resolved(work) = LIMITATION.optional.status {
                Some(work.as_str())
            } else {
                None
            }
        }
    }

    pub(crate) fn reason() -> Option<&'static str> {
        accepted::reason()
    }

    pub(crate) fn resolved_work() -> Option<&'static str> {
        resolved::work()
    }
}

#[test]
fn facade_macros_carry_the_limitation_status() {
    assert_eq!(status_section::reason(), Some("не чиним"));
    assert_eq!(status_section::resolved_work(), Some("w-fix"));
    assert_eq!(
        dacc::LimitationOptional::NONE.status,
        dacc::LimitationStatus::Live
    );
}

/// Скрытый модуль `__layers` держит ровно те слои, что называет порождённый код: таблица скана и
/// модуль фасада не расходятся. Слой, добавленный в таблицу и не добавленный в модуль (или
/// наоборот), — красный тест или ошибка компиляции здесь.
#[test]
fn the_hidden_layers_module_holds_the_layers_the_generated_code_names() {
    use dacc::__layers::{
        dacc_core as via_core, dacc_knowledge as via_knowledge, dacc_work as via_work,
    };
    macro_rules! held {
        ($($layer:ident),*) => {{
            $( #[expect(unused_imports, reason = "импорт проверяет только путь слоя")] use dacc::__layers::$layer; )*
            [$(stringify!($layer)),*]
        }};
    }
    let held = held![dacc_core, dacc_knowledge, dacc_work];
    assert_eq!(held, dacc_scan::LAYER_CRATES);
    // Слои достижимы по тому пути, на который переписывается порождённый текст.
    std::hint::black_box::<via_core::NonEmptyStr>(via_core::NonEmptyStr::new("x"));
    let _: via_work::WorkState = via_work::WorkState::Planned;
    let _: via_knowledge::DocStatus = via_knowledge::DocStatus::Active;
}

/// То, чем пользуется реестр на одном фасаде кроме записей: разметка кода, меры правил и ссылка
/// на знание в ответе заявки.
#[test]
fn facade_names_what_a_facade_only_registry_uses() {
    #[dacc::doc_anchor(id = "facade-anchor")]
    #[dacc::governed_by("adr-2026-001")]
    struct Marked;
    let _: Marked = Marked;
    let measure: dacc::Measure = dacc::Measure::FileLines {
        limit: 500,
        test_limit: 500,
    };
    let _: dacc::MeasureOf<dacc::Static> = measure;
    // Строка держит имя типа `MeasureBuf` в фасаде.
    let _: fn(dacc::MeasureBuf) = drop;
    let by = dacc::KnowledgeRef::Adr(dacc::AdrRef::__from_scan("adr-2026-001"));
    assert!(matches!(by, dacc::KnowledgeRef::Adr(_)));
}

/// Точки входа фасада выбирают режим имён: `dacc::emit_registry` и `dacc::emit_markup` пишут слои
/// через `::dacc::__layers::`, а прямые `dacc_scan::emit_registry` и `anchors::emit_markup` —
/// прежними именами. Различие между ними и есть выбор режима точкой входа.
#[test]
fn the_facade_entry_points_choose_the_facade_mode() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dacc-facade-entry-{}", std::process::id()));
    std::fs::remove_dir_all(&base).unwrap_or_default();
    let registry = base.join("registry");
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
    ] {
        std::fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    std::fs::write(
        registry.join("adr/adr-x.rs"),
        "dacc::adr!(status: DocStatus::Active,);",
    )
    .expect("решение записано");
    let src = base.join("src");
    std::fs::create_dir_all(&src).expect("исходники");
    let read = |out: &std::path::Path, name: &str| {
        std::fs::read_to_string(out.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
    };

    let facade_out = base.join("facade-out");
    std::fs::create_dir_all(&facade_out).expect("выход");
    dacc::emit_registry(&registry, &[src.as_path()], &facade_out).expect("скан фасада");
    dacc::emit_markup(&registry, &[src.as_path()], &facade_out).expect("разметка фасада");
    let direct_out = base.join("direct-out");
    std::fs::create_dir_all(&direct_out).expect("выход");
    dacc_scan::emit_registry(&registry, &[src.as_path()], &direct_out).expect("скан");
    dacc_scan::anchors::emit_markup(&registry, &[src.as_path()], &direct_out).expect("разметка");

    for name in [
        "adr.rs",
        "plan.rs",
        "anchors.rs",
        "governed.rs",
        "workspace.rs",
    ] {
        let facade = read(&facade_out, name);
        let direct = read(&direct_out, name);
        assert!(
            facade.contains("::dacc::__layers::dacc_"),
            "{name} фасада: {facade}"
        );
        assert!(!direct.contains("__layers"), "{name} прямого: {direct}");
        assert!(
            direct.contains("dacc_core::") || direct.contains("dacc_work::"),
            "{name}: {direct}"
        );
    }
}
