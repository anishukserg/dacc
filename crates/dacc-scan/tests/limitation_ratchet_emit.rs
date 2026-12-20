//! Порождённый текст храповика состояний ограничений (работа w-1-1-0-limitation-ratchet): по одному
//! утверждению на запись, называющему её slug; порождает его только `emit_registry`, а
//! `emit_limitation_checks`, который зовёт `build.rs` потребителя, собранный из отдельных функций,
//! остался прежним и состояний работ не знает. Скан не разбирает значение поля `status`,
//! поэтому текст не зависит от состояния записи, а само состояние судит сборка — тест
//! `limitation_ratchet_build`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use std::fs;

#[path = "support/registry_build.rs"]
mod registry_build;
use dacc_scan::plan::{emit_limitation_checks, emit_limitation_lifecycle_checks};
use dacc_scan::{ScannedSlug, Status};
use registry_build::{emit, fixture, without_status_class};

const GROUP: &str = "dacc-scan-one-include";

/// Реестр с ограничениями, записанными с секциями `statuses`, и порождённый для него `plan.rs`; корень каждого свой, и в
/// тексте его путь заменён на `<root>`.
fn plan_of(tag: &str, statuses: &[&str]) -> String {
    let root = fixture(GROUP, tag, None, &[]);
    for (n, status) in statuses.iter().enumerate() {
        let slug = format!("l-{n}");
        let text = format!(
            "dacc_work::limitation!({slug:?},\n    title: dacc_core::NonEmptyStr::new(\"О\"),\n    \
             violated: dacc_core::NonEmptyStr::new(\"Р\"){status}\n);\n"
        );
        fs::write(root.join(format!("registry/limitation/{slug}.rs")), text).expect("запись");
    }
    emit(&root)
        .expect("скан")
        .replace(&root.display().to_string(), "<root>")
}

fn entry(slug: &str) -> ScannedSlug {
    ScannedSlug {
        slug: slug.to_owned(),
        status: Status::Draft,
        file: String::new(),
    }
}

/// Реестр без ограничений утверждения храповика не получает; с ограничениями — по одному на запись,
/// называющему её, и храповик не зависит от статуса записи: от неё зависят только утверждения о классе
/// статуса, прочитанном из текста (работа w-limitation-status-agreement).
#[test]
fn each_limitation_gets_one_lifecycle_check_naming_it() {
    let none = plan_of("ratchet-emit-none", &[]);
    assert!(!none.contains("limitation_lifecycle"), "{none}");

    let live = plan_of("ratchet-emit-live", &["", ""]);
    let mixed = plan_of(
        "ratchet-emit-mixed",
        &[
            ";\n    status: dacc_work::LimitationStatus::Accepted(dacc_core::NonEmptyStr::new(\"не чиним\"))",
            ";\n    status: dacc_work::LimitationStatus::Live",
        ],
    );
    assert_eq!(
        without_status_class(&live),
        without_status_class(&mixed),
        "храповик не читает значение статуса"
    );
    assert_eq!(live.matches("limitation_lifecycle(").count(), 2, "{live}");
    for (n, ident) in ["l_0", "l_1"].iter().enumerate() {
        let slug = format!("l-{n}");
        assert!(
            live.contains(&format!(
                "match dacc_work::limitation_lifecycle(&{ident}::LIMITATION, ALL_WORK, WORK_STATES)"
            )),
            "{live}"
        );
        for case in [
            format!("the limitation {slug} is Live, but no work that declares it is in flight and at least one has landed: mark it Resolved"),
            format!("the limitation {slug} is Resolved by a work that has not landed"),
            "cargo dacc journal import --work <the basis work> --land <that work>".to_owned(),
            format!("the limitation {slug} is Resolved by a work that was abandoned"),
            format!("the limitation {slug} is Resolved by a work that does not declare it"),
            // Имя работы в работе вклеивается при вычислении: сообщение — две части вокруг него.
            format!("dacc_work::LimitationLifecycle::ResolvedWhileWorkInFlight(work) => panic!(\"{{}}\", dacc_work::__refusal(&[\"dacc: the limitation {slug} is Resolved, but the Divergence work \", work, \" that declares it is still Planned or Started: the record stays Live until that work lands or is abandoned; a work that landed before the journal began counts as Planned, so record its landing with cargo dacc journal import --work <the basis work> --land <that work>\"]).as_str())"),
        ] {
            assert!(live.contains(&case), "{case}\n{live}");
        }
    }
}

/// Ограничение (a) брифа: `emit_limitation_checks` — прежнее одно агрегатное утверждение без
/// `WORK_STATES`, и в нём нет нового имени: `build.rs`, собранный из отдельных функций, может не
/// порождать `WORK_STATES`, и новое имя его бы сломало. Новое утверждение — отдельная функция,
/// а `emit_registry` её зовёт: в порождённом им плане и прежнее, и новое.
#[test]
fn the_separate_emitter_stays_without_states_and_emit_registry_adds_the_check() {
    let entries = [entry("l-0"), entry("l-1")];
    let old = emit_limitation_checks(&entries);
    assert_eq!(
        old,
        "// Every limitation is declared by a Divergence work — the compiler evaluates it.\n\
         const _: () = assert!(dacc_work::limitations_declared(ALL_LIMITATIONS, ALL_WORK), \
         \"dacc: a limitation is not declared by a Divergence work\");\n"
    );
    assert!(!old.contains("WORK_STATES"), "{old}");
    assert!(!old.contains("limitation_lifecycle"), "{old}");

    let own = emit_limitation_lifecycle_checks(&entries);
    assert!(own.contains("WORK_STATES"), "{own}");
    assert_eq!(emit_limitation_lifecycle_checks(&[]), "");

    let plan = plan_of("ratchet-emit-registry", &["", ""]);
    assert!(plan.contains(&old), "прежнее утверждение дословно\n{plan}");
    assert!(plan.contains(&own), "{plan}");
}

/// Режим фасада переписывает и новое имя: путь слоя в порождённом тексте — через `__layers`, и
/// прямого `dacc_work::` у нового утверждения не остаётся.
#[test]
fn the_facade_mode_rewrites_the_lifecycle_check_like_the_others() {
    let root = fixture(GROUP, "ratchet-emit-facade", None, &[]);
    fs::write(
        root.join("registry/limitation/l-x.rs"),
        "dacc_work::limitation!(\"l-x\",\n    title: dacc_core::NonEmptyStr::new(\"О\"),\n    \
         violated: dacc_core::NonEmptyStr::new(\"Р\")\n);\n",
    )
    .expect("запись");
    let out = root.join("out-facade");
    fs::create_dir_all(&out).expect("каталог выхода");
    dacc_scan::emit_registry_facade(&root.join("registry"), &[], &out).expect("скан фасада");
    let plan = fs::read_to_string(out.join("plan.rs")).expect("plan.rs порождён");
    for name in [
        "::dacc::__layers::dacc_work::limitation_lifecycle(&l_x::LIMITATION, ALL_WORK, WORK_STATES)",
        "::dacc::__layers::dacc_work::LimitationLifecycle::Consistent",
        "::dacc::__layers::dacc_work::LimitationLifecycle::ResolvedByWrongOrigin",
        "::dacc::__layers::dacc_work::LimitationLifecycle::ResolvedByAbandonedWork",
        "::dacc::__layers::dacc_work::__refusal(&[",
    ] {
        assert!(plan.contains(name), "{name}\n{plan}");
    }
    assert!(!plan.contains(" dacc_work::limitation_lifecycle"), "{plan}");
    assert!(!plan.contains(" dacc_work::LimitationLifecycle"), "{plan}");
}
