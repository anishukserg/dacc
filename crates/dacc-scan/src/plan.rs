//! Скан реестров слоя работы: направления, срезы, единицы работы.
//!
//! Устроен как скан решений: один документ — один файл с каноническим
//! именем, константа-ссылка на каждый, сверка идентификатора с компилятором.
//! Сверх того порождается правило, связывающее две записи: радиус работы не
//! выше потолка её среза. Оно вычисляется в `const`, поэтому нарушение —
//! ошибка компиляции, а не находка валидатора.

use crate::{ScanError, ScannedSlug};
use dacc_core::anchor_rules::slug_ident;
use std::{fmt::Write as _, path::Path};

mod intake;
mod limitation_status;
mod optional;
mod record_id;
#[cfg(test)]
mod record_id_tests;
mod review;

pub(crate) use limitation_status::emit_limitation_status_checks;

/// Вид реестра слоя работы и имена того, что для него порождается.
#[derive(Debug)]
pub struct PlanKind {
    macro_name: &'static str,
    module: &'static str,
    reference: &'static str,
    record: &'static str,
    /// Крейт, владеющий типом записи: `dacc_work` или `dacc_knowledge`.
    crate_name: &'static str,
    item: &'static str,
    all: &'static str,
    /// Запись вида в документации порождённого кода: «Slice 3».
    noun: &'static str,
    /// Он же строчной буквой: «Reference to slice 3». Падежей у английского
    /// нет, но регистр в середине фразы другой, поэтому форма отдельная.
    lower: &'static str,
    /// Множественное число: «References to slices».
    plural: &'static str,
}

/// Реестр направлений.
pub const THRUSTS: PlanKind = PlanKind {
    macro_name: "thrust",
    module: "thrust",
    reference: "ThrustRef",
    record: "Thrust",
    crate_name: "dacc_work",
    item: "THRUST",
    all: "ALL_THRUSTS",
    noun: "Thrust",
    lower: "thrust",
    plural: "thrusts",
};

/// Реестр срезов.
pub const SLICES: PlanKind = PlanKind {
    macro_name: "slice",
    module: "slice",
    reference: "SliceRef",
    record: "Slice",
    crate_name: "dacc_work",
    item: "SLICE",
    all: "ALL_SLICES",
    noun: "Slice",
    lower: "slice",
    plural: "slices",
};

/// Реестр единиц работы.
pub const WORK: PlanKind = PlanKind {
    macro_name: "work",
    module: "work",
    reference: "WorkRef",
    record: "WorkItem",
    crate_name: "dacc_work",
    item: "WORK",
    all: "ALL_WORK",
    noun: "Work item",
    lower: "work item",
    plural: "work items",
};

/// Реестр обязательств (решение 35).
pub const OBLIGATIONS: PlanKind = PlanKind {
    macro_name: "obligation",
    module: "obligation",
    reference: "ObligationRef",
    record: "Obligation",
    crate_name: "dacc_work",
    item: "OBLIGATION",
    all: "ALL_OBLIGATIONS",
    noun: "Obligation",
    lower: "obligation",
    plural: "obligations",
};

/// Реестр ограничений: расхождение фактического с заявленным, объявленное
/// отдельной записью, на которую ссылается работа `WorkOrigin::Divergence`.
pub const LIMITATIONS: PlanKind = PlanKind {
    macro_name: "limitation",
    module: "limitation",
    reference: "LimitationRef",
    record: "Limitation",
    crate_name: "dacc_work",
    item: "LIMITATION",
    all: "ALL_LIMITATIONS",
    noun: "Limitation",
    lower: "limitation",
    plural: "limitations",
};

/// Реестр правил о форме дерева (срез s-rules-entry): мера и известный долг.
pub const RULES: PlanKind = PlanKind {
    macro_name: "rule",
    module: "rule",
    reference: "RuleRef",
    record: "Rule",
    crate_name: "dacc_work",
    item: "RULE",
    all: "ALL_RULES",
    noun: "Rule",
    lower: "rule",
    plural: "rules",
};

/// Реестр инструкций повышения версии (решение 44).
pub const UPGRADES: PlanKind = PlanKind {
    macro_name: "upgrade",
    module: "upgrade",
    reference: "UpgradeRef",
    record: "Upgrade",
    crate_name: "dacc_work",
    item: "UPGRADE",
    all: "ALL_UPGRADES",
    noun: "Upgrade",
    lower: "upgrade",
    plural: "upgrades",
};

/// Реестр инвариантов (решение 45).
pub const INVARIANTS: PlanKind = PlanKind {
    macro_name: "invariant",
    module: "invariant",
    reference: "InvariantRef",
    record: "Invariant",
    crate_name: "dacc_knowledge",
    item: "INVARIANT",
    all: "ALL_INVARIANTS",
    noun: "Invariant",
    lower: "invariant",
    plural: "invariants",
};

/// Реестр независимых чтений (решение 46).
pub const REVIEWS: PlanKind = PlanKind {
    macro_name: "review",
    module: "review",
    reference: "ReviewRef",
    record: "Review",
    crate_name: "dacc_knowledge",
    item: "REVIEW",
    all: "ALL_REVIEWS",
    noun: "Review",
    lower: "review",
    plural: "reviews",
};

/// Реестр гарантий (решение 41): обещание, атакующий тест и позитивный
/// контроль одной записью.
pub const GUARANTEES: PlanKind = PlanKind {
    macro_name: "guarantee",
    module: "guarantee",
    reference: "GuaranteeRef",
    record: "Guarantee",
    crate_name: "dacc_knowledge",
    item: "GUARANTEE",
    all: "ALL_GUARANTEES",
    noun: "Guarantee",
    lower: "guarantee",
    plural: "guarantees",
};

/// Реестр объявлений уровня внедрения: запись level! наравне с прочими
/// реестрами проходит полный скан, а не читается текстом.
pub const LEVELS: PlanKind = PlanKind {
    macro_name: "level",
    module: "level",
    reference: "LevelRef",
    record: "Conformance",
    crate_name: "dacc_work",
    item: "LEVEL",
    all: "ALL_LEVELS",
    noun: "Conformance declaration",
    lower: "conformance declaration",
    plural: "conformance declarations",
};

/// Реестр профилей допуска исполнителя (срез s-executor-admission):
/// идентичность и три права одной записью.
pub const ADMISSIONS: PlanKind = PlanKind {
    macro_name: "admission",
    module: "admission",
    reference: "AdmissionRef",
    record: "AdmissionProfile",
    crate_name: "dacc_work",
    item: "ADMISSION",
    all: "ALL_ADMISSIONS",
    noun: "Admission profile",
    lower: "admission profile",
    plural: "admission profiles",
};

/// Реестр компонентов: члены рабочего пространства с подсистемой, владельцем и
/// входом в правила (решение 56).
pub const COMPONENTS: PlanKind = PlanKind {
    macro_name: "component",
    module: "component",
    reference: "ComponentRef",
    record: "Component",
    crate_name: "dacc_work",
    item: "COMPONENT",
    all: "ALL_COMPONENTS",
    noun: "Component",
    lower: "component",
    plural: "components",
};

/// Реестр входящих: заявки, вопросы, наблюдения и предложения со сроком и
/// исходом (решение 65).
pub const INTAKES: PlanKind = PlanKind {
    macro_name: "intake",
    module: "intake",
    reference: "IntakeRef",
    record: "Intake",
    crate_name: "dacc_work",
    item: "INTAKE",
    all: "ALL_INTAKES",
    noun: "Intake",
    lower: "intake",
    plural: "intakes",
};

pub(crate) use intake::emit_intake_checks;
pub use optional::THIRD_PARTIES;
pub(crate) use optional::{scan_checked, scan_optional};
pub(crate) use review::emit_review_links;

/// Сканирует каталог реестра одного вида.
///
/// # Errors
///
/// Каталог не читается либо запись реестра нарушает форму.
pub fn scan_plan(dir: &Path, kind: &PlanKind) -> Result<Vec<ScannedSlug>, ScanError> {
    let entries = crate::scan_slug_dir(dir, kind.macro_name)?;
    // Идентификатор-литерал записи совпадает с именем её файла: иначе `id`
    // записи и ссылка на неё расходятся (работа w-record-id-check).
    for entry in &entries {
        let text =
            std::fs::read_to_string(&entry.file).map_err(|e| ScanError::Io(e.to_string()))?;
        record_id::check_record_id(&text, kind.macro_name, &entry.slug, &entry.file)?;
    }
    Ok(entries)
}

/// Порождает модули файлов, модуль констант-ссылок, сверку идентификаторов
/// и список записей вида.
#[must_use]
pub fn emit_plan(entries: &[ScannedSlug], kind: &PlanKind) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    // Каждый публичный элемент документирован: порождённый код собирается под
    // строгим профилем lints продукта (решение 16).
    for e in entries {
        let ident = slug_ident(&e.slug);
        let slug = e.slug.as_str();
        let file = e.file.as_str();
        let _ = writeln!(
            out,
            "/// {} {}.\n#[path = {file:?}]\npub mod {ident};",
            kind.noun, slug
        );
    }

    let _ = writeln!(
        out,
        "\n/// References to {}: a path to a constant instead of a number.\n#[allow(non_upper_case_globals, unused_imports)]\npub mod {} {{\n    use dacc_core::{};",
        kind.plural, kind.module, kind.reference
    );
    for e in entries {
        let ident = slug_ident(&e.slug);
        let slug = e.slug.as_str();
        let _ = writeln!(
            out,
            "    /// Reference to {low} {slug}.\n    pub const {ident}: {r} = {r}::__from_scan({slug:?});",
            low = kind.lower,
            r = kind.reference
        );
    }
    out.push_str("}\n\n");

    let _ = writeln!(
        out,
        "\n/// All {} of the registry.\npub static {}: &[&{}::{}] = &[",
        kind.plural, kind.all, kind.crate_name, kind.record
    );
    for e in entries {
        let ident = slug_ident(&e.slug);
        let _ = writeln!(out, "    &{}::{},", ident, kind.item);
    }
    out.push_str("];\n\n");
    out
}

/// Утверждения «радиус работы не выше потолка среза». Порождаются после
/// списков срезов и работ: ссылаются на `ALL_SLICES`.
#[must_use]
pub fn emit_work_checks(work: &[ScannedSlug]) -> String {
    let mut out = String::from(
        "// The radius of a work item is within its slice ceiling — the compiler evaluates it.\n",
    );
    for w in work {
        let ident = slug_ident(&w.slug);
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::radius_within_slice(&{ident}::WORK, ALL_SLICES), \"dacc: the radius of {ident} is above the ceiling of its slice\");",
        );
    }
    out
}

/// Утверждения «работа с происхождением Toil не выше Local». Порождаются на
/// каждую единицу работы: правило связывает происхождение и радиус, а вычисляет
/// его компилятор.
#[must_use]
pub fn emit_toil_checks(work: &[ScannedSlug]) -> String {
    let mut out = String::from(
        "// A Toil work item cannot declare a radius above Local — the compiler evaluates it.\n",
    );
    for w in work {
        let ident = slug_ident(&w.slug);
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::toil_within_local_radius(&{ident}::WORK), \"dacc: the Toil work {ident} declares a radius above Local\");",
        );
    }
    out
}

/// Утверждения «работа Toil, которая ещё не посажена, не выше Local», по одному на каждую единицу
/// работы: сообщение называет её, и в реестре на сотни работ нарушителя не искать поиском. Норма
/// появилась позже, чем были посажены работы, и прошлого не меняет (дефект, работа
/// w-toil-landed-radius): утверждение читает `WORK_STATES`, которое порождает скан журнала, и
/// посаженная, посаженная из истории и снятая работа его не нарушает. Зовёт эту функцию только
/// `emit_registry`. `build.rs`, собранный из отдельных функций, может не порождать `WORK_STATES`
/// там, где зовёт [`emit_toil_checks`], и новое имя не должно его ломать, поэтому такой `build.rs`
/// остаётся на прежнем порождателе, который состояний не знает.
#[must_use]
pub fn emit_unsettled_toil_checks(work: &[ScannedSlug]) -> String {
    let mut out = String::from(
        "// A Toil work item that is not landed yet cannot declare a radius above Local — the compiler evaluates it.\n",
    );
    for w in work {
        let ident = slug_ident(&w.slug);
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::toil_radius_settled(&{ident}::WORK, WORK_STATES), \"dacc: the Toil work {ident} declares a radius above Local\");",
        );
    }
    out
}

/// Утверждение «каждое обязательство погашено приземлённой работой с
/// происхождением `WorkOrigin::Obligation`» (решение 35).
/// Порождается, когда в реестре есть обязательства: правило связывает
/// обязательства, работы и свёртку журнала, а вычисляет его компилятор.
#[must_use]
pub fn emit_obligation_checks(obligations: &[ScannedSlug]) -> String {
    if obligations.is_empty() {
        return String::new();
    }
    String::from(
        "// Every obligation is redeemed by a landed work with WorkOrigin::Obligation — the compiler evaluates it (decision 35).\nconst _: () = assert!(dacc_work::obligations_redeemed(ALL_OBLIGATIONS, ALL_WORK, WORK_STATES), \"dacc: an obligation is not redeemed by a landed discharge work\");\n",
    )
}

/// Утверждение «каждое решение или спецификация с `introduces_norm`: true имеет
/// исполнителя или обязательство» (работа w-obligation-gate-both-ways).
/// Порождается только при наличии слоя работы — у knowledge-only реестра
/// (демо) нет ни исполнителей, ни обязательств. Скан не разбирает поле
/// `introduces_norm`, его значение вычисляет компилятор по константам.
#[must_use]
pub fn emit_norm_checks(has_work_layer: bool) -> String {
    if !has_work_layer {
        return String::new();
    }
    String::from(
        "// Every norm-bearing decision or specification has an executor or an obligation — the compiler evaluates it (w-obligation-gate-both-ways).\nconst _: () = assert!(dacc_work::norms_reconciled(NORM_ADRS, NORM_RFCS, ALL_OBLIGATIONS, ALL_WORK, WORK_STATES), \"dacc: a norm introduced by a decision or specification has no executor and no obligation\");\n",
    )
}

/// Утверждение «каждое ограничение объявлено работой с происхождением
/// `WorkOrigin::Divergence`, ссылающейся на него путём».
/// Порождается, когда в реестре есть ограничения.
#[must_use]
pub fn emit_limitation_checks(limitations: &[ScannedSlug]) -> String {
    if limitations.is_empty() {
        return String::new();
    }
    String::from(
        "// Every limitation is declared by a Divergence work — the compiler evaluates it.\nconst _: () = assert!(dacc_work::limitations_declared(ALL_LIMITATIONS, ALL_WORK), \"dacc: a limitation is not declared by a Divergence work\");\n",
    )
}

/// Утверждения «принятое ограничение не объявлено живой работой Divergence», по одному на
/// каждое ограничение: сообщение называет его slug, и в реестре на сотни ограничений нарушителя
/// не искать поиском (ADR-2026-077, у записи одно состояние). Скан не читает поле `status`,
/// поэтому утверждение порождается для каждого, а не принятое ограничение компилятор пропускает
/// (класс статуса из текста сверяет `emit_limitation_status_checks`).
/// Утверждение читает `WORK_STATES`, которое порождает скан журнала: снятая работа принятию не
/// мешает. Зовёт эту функцию только `emit_registry`. `build.rs`, собранный из отдельных функций,
/// может не порождать `WORK_STATES` там, где зовёт [`emit_limitation_checks`], и новое имя не
/// должно его ломать, поэтому такой `build.rs` этой сверки не получает.
#[must_use]
pub fn emit_accepted_limitation_checks(limitations: &[ScannedSlug]) -> String {
    if limitations.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "// An accepted limitation is not declared by a live Divergence work — the compiler evaluates it.\n",
    );
    for l in limitations {
        let ident = slug_ident(&l.slug);
        let slug = l.slug.as_str();
        let _ = writeln!(
            out,
            "const _: () = assert!(dacc_work::accepted_limitation_unclaimed(&{ident}::LIMITATION, ALL_WORK, WORK_STATES), \"dacc: the limitation {slug} is accepted (status: LimitationStatus::Accepted(…)) and a live Divergence work declares it: a record has one state, drop the work or change the status\");",
        );
    }
    out
}

/// Утверждения «состояние ограничения не расходится с журналом» (храповик ADR-2026-078, работа
/// w-1-1-0-limitation-ratchet), по одному на каждое ограничение: приговор `limitation_lifecycle`
/// и сообщение у каждого случая своё, называющее slug и следующий шаг. Эта функция не читает поле
/// `status` и состояния работ, поэтому утверждение порождается для каждой записи, а честное
/// состояние компилятор пропускает. Утверждение читает `WORK_STATES`, которое порождает скан
/// журнала. Зовёт эту функцию только `emit_registry`: `build.rs`, собранный из отдельных
/// функций, может не порождать `WORK_STATES` там, где зовёт [`emit_limitation_checks`], и новое
/// имя не должно его ломать, поэтому [`emit_limitation_checks`] остался прежним, а такой `build.rs`
/// этой сверки не получает. Запасная ветвь закрывает перечень приговоров, открытый у `dacc-work`.
#[must_use]
pub fn emit_limitation_lifecycle_checks(limitations: &[ScannedSlug]) -> String {
    if limitations.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "// A limitation state agrees with the journal: Live is not closed by landed works, Resolved names a landed declaring work — the compiler evaluates it.\n",
    );
    for l in limitations {
        let ident = slug_ident(&l.slug);
        let slug = l.slug.as_str();
        let live = format!("dacc: the limitation {slug} is Live, but no work that declares it is in flight and at least one has landed: mark it Resolved by adding `; status: LimitationStatus::Resolved(crate::work::<the landed work>)` to the record (cargo dacc refs {slug} names the declaring works); a work that is landing now takes the record in the same commit: cargo dacc work done <the work> -- <the record file>; or plan a new Divergence work if it is still open");
        let unlanded = format!("dacc: the limitation {slug} is Resolved by a work that has not landed: land the work if it is in flight, with this record in the same commit (cargo dacc work done <the work> -- <the record file>); if it landed before the journal began, record the landing with cargo dacc journal import --work <the basis work> --land <that work>; or name the work that did land in the status (cargo dacc refs {slug})");
        let abandoned = format!("dacc: the limitation {slug} is Resolved by a work that was abandoned: it can never land, so name the work that did land in the status (cargo dacc refs {slug}), or restore Live");
        let origin = format!("dacc: the limitation {slug} is Resolved by a work that does not declare it: the work must have the origin Divergence naming {slug}, or Defect (cargo dacc refs {slug} names the declaring works)");
        // `panic!` в константе принимает только литерал или единственный `{}`: имя работы в
        // работе вклеивает `__refusal` между двумя кусками.
        let before = format!("dacc: the limitation {slug} is Resolved, but the Divergence work ");
        let after = " that declares it is still Planned or Started: the record stays Live until that work lands or is abandoned; a work that landed before the journal began counts as Planned, so record its landing with cargo dacc journal import --work <the basis work> --land <that work>";
        let unknown = format!("dacc: the limitation {slug} got a verdict this dacc-scan does not know: update dacc-scan to the version of dacc-work");
        let _ = writeln!(
            out,
            "const _: () = match dacc_work::limitation_lifecycle(&{ident}::LIMITATION, ALL_WORK, WORK_STATES) {{\n    dacc_work::LimitationLifecycle::Consistent => {{}}\n    dacc_work::LimitationLifecycle::LiveYetAWorkLanded => panic!({live:?}),\n    dacc_work::LimitationLifecycle::ResolvedByUnlandedWork => panic!({unlanded:?}),\n    dacc_work::LimitationLifecycle::ResolvedByAbandonedWork => panic!({abandoned:?}),\n    dacc_work::LimitationLifecycle::ResolvedByWrongOrigin => panic!({origin:?}),\n    dacc_work::LimitationLifecycle::ResolvedWhileWorkInFlight(work) => panic!(\"{{}}\", dacc_work::__refusal(&[{before:?}, work, {after:?}]).as_str()),\n    _ => panic!({unknown:?}),\n}};",
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;
    use std::fs;

    fn registry(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-plan-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    const WORK_1: &str = "dacc_work::work!(\"w-001\", title: NonEmptyStr::new(\"x\"),);";

    #[test]
    fn scans_work_with_canonical_names() {
        let dir = registry("ok", &[("w-001.rs", WORK_1)]);
        let found = scan_plan(&dir, &WORK).unwrap();
        assert_eq!(found[0].slug, "w-001");
    }

    #[test]
    fn rejects_non_slug_work_file() {
        let dir = registry("bad", &[("W1.rs", WORK_1)]);
        let err = scan_plan(&dir, &WORK).expect_err("W1.rs принят");
        assert!(err.to_string().contains("slug id"), "{err}");
    }

    #[test]
    fn emits_refs_list_and_radius_checks() {
        let entries = vec![ScannedSlug {
            slug: "w-001".into(),
            status: Status::Draft,
            file: "/x/w-001.rs".into(),
        }];
        let code = emit_plan(&entries, &WORK);
        crate::tests::assert_no_swallowed_checks("plan", &code);
        for checks in [
            emit_work_checks(&entries),
            emit_toil_checks(&entries),
            emit_unsettled_toil_checks(&entries),
        ] {
            crate::tests::assert_no_swallowed_checks("plan checks", &checks);
        }
        assert!(
            code.contains("pub const w_001: WorkRef = WorkRef::__from_scan(\"w-001\");"),
            "{code}"
        );
        assert!(
            code.contains("pub static ALL_WORK: &[&dacc_work::WorkItem]"),
            "{code}"
        );
        assert!(
            emit_work_checks(&entries).contains("radius_within_slice(&w_001::WORK, ALL_SLICES)")
        );
    }

    /// Решение 35: реестр обязательств порождает ссылки и список.
    #[test]
    fn emits_obligations_list() {
        let entries = vec![ScannedSlug {
            slug: "o-fix-x".into(),
            status: Status::Draft,
            file: "/x/o-fix-x.rs".into(),
        }];
        let code = emit_plan(&entries, &OBLIGATIONS);
        crate::tests::assert_no_swallowed_checks("plan obligations", &code);
        assert!(
            code.contains(
                "pub const o_fix_x: ObligationRef = ObligationRef::__from_scan(\"o-fix-x\");"
            ),
            "{code}"
        );
        assert!(
            code.contains("pub static ALL_OBLIGATIONS: &[&dacc_work::Obligation]"),
            "{code}"
        );
    }

    /// Решение 35: скан порождает утверждение погашения только при наличии
    /// обязательств; пустой реестр обязательств утверждения не порождает.
    #[test]
    fn emits_obligation_redemption_check_only_when_needed() {
        let entry = ScannedSlug {
            slug: "o-fix-x".into(),
            status: Status::Draft,
            file: "/x/o-fix-x.rs".into(),
        };
        let code = emit_obligation_checks(&[entry]);
        crate::tests::assert_no_swallowed_checks("obligation checks", &code);
        crate::tests::assert_no_swallowed_checks("norm checks", &emit_norm_checks(true));
        assert!(
            code.contains("obligations_redeemed(ALL_OBLIGATIONS, ALL_WORK, WORK_STATES)"),
            "{code}"
        );
        assert_eq!(emit_obligation_checks(&[]), "");
    }

    /// Toil-ограничение радиуса порождается на каждую единицу работы.
    #[test]
    fn emits_toil_radius_checks() {
        let entries = vec![ScannedSlug {
            slug: "w-001".into(),
            status: Status::Draft,
            file: "/x/w-001.rs".into(),
        }];
        assert!(
            emit_toil_checks(&entries).contains("toil_within_local_radius(&w_001::WORK)"),
            "{}",
            emit_toil_checks(&entries)
        );
    }

    /// Утверждение о радиусе Toil, читающее состояние работы (дефект, работа
    /// w-toil-landed-radius): по одному на работу, с прежним текстом, называющим работу, и без
    /// прежней сверки, которая состояний не знает.
    #[test]
    fn emits_unsettled_toil_checks_that_read_the_work_state() {
        let entries: Vec<ScannedSlug> = ["w-001", "w-002"]
            .iter()
            .map(|slug| ScannedSlug {
                slug: (*slug).into(),
                status: Status::Draft,
                file: format!("/x/{slug}.rs"),
            })
            .collect();
        let checks = emit_unsettled_toil_checks(&entries);
        crate::tests::assert_no_swallowed_checks("unsettled toil checks", &checks);
        for ident in ["w_001", "w_002"] {
            let line = format!(
                "const _: () = assert!(dacc_work::toil_radius_settled(&{ident}::WORK, WORK_STATES), \"dacc: the Toil work {ident} declares a radius above Local\");"
            );
            assert!(checks.contains(&line), "{line}\n{checks}");
        }
        assert_eq!(
            checks.matches("const _: () = assert!").count(),
            2,
            "{checks}"
        );
        assert!(!checks.contains("toil_within_local_radius"), "{checks}");
        assert_eq!(
            emit_unsettled_toil_checks(&[]).matches("assert!").count(),
            0,
            "реестр без работ не получает утверждений"
        );
    }

    /// Прежний порождатель остаётся как был: его может звать `build.rs`, собранный из отдельных
    /// функций, у которого нет `WORK_STATES` там, где он зовёт этот.
    #[test]
    fn the_stateless_toil_checks_stay_as_they_were() {
        let entries = vec![ScannedSlug {
            slug: "w-001".into(),
            status: Status::Draft,
            file: "/x/w-001.rs".into(),
        }];
        let checks = emit_toil_checks(&entries);
        assert!(!checks.contains("WORK_STATES"), "{checks}");
        assert!(
            checks.contains(
                "const _: () = assert!(dacc_work::toil_within_local_radius(&w_001::WORK), \"dacc: the Toil work w_001 declares a radius above Local\");"
            ),
            "{checks}"
        );
    }
}
