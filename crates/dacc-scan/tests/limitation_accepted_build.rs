//! Принятое ограничение в настоящем реестре, собранном `cargo build` (ADR-2026-078, работы
//! w-limitation-accepted и w-1-1-0-limitation-status): ограничение со статусом Accepted
//! (`; status: LimitationStatus::Accepted(…)`) не требует работы Divergence, ограничение
//! Live требует, как прежде, а Accepted вместе с живой такой работой — отказ при сборке,
//! называющий состояние и ограничение; снятая работа принятию не мешает, а Resolved без
//! работы собирается — требование к её приземлению вводит храповик отдельной работой.
//! Скан не читает значение поля: утверждения вычисляет компилятор, поэтому проверка —
//! сборка, и в обеих формах реестра — прямой (слои `dacc-*`) и на одном фасаде `dacc`.

use std::fs;
use std::path::Path;

#[path = "support/facade_registry.rs"]
mod facade_registry;
#[path = "support/registry_build.rs"]
mod registry_build;
use facade_registry::facade_fixture;
use registry_build::{cargo_build, emit, fixture, stderr};

/// Группа делит каталог сборки с тестом одного include: зависимости собираются один раз.
const GROUP: &str = "dacc-scan-one-include";

/// Форма реестра: пути слоёв в записях.
#[derive(Clone, Copy)]
struct Form {
    tag: &'static str,
    /// Крейт макросов записей и типов: `dacc_work` или `dacc`.
    work: &'static str,
    /// Крейт `NonEmptyStr`, `taxon!` и `BlastRadius`: `dacc_core` или `dacc`.
    core: &'static str,
}

const DIRECT: Form = Form {
    tag: "direct",
    work: "dacc_work",
    core: "dacc_core",
};

const FACADE: Form = Form {
    tag: "facade",
    work: "dacc",
    core: "dacc",
};

impl Form {
    fn fixture(self, case: &str) -> std::path::PathBuf {
        let tag = format!("{}-{case}", self.tag);
        if self.work == "dacc" {
            facade_fixture(GROUP, &tag)
        } else {
            fixture(GROUP, &tag, None, &[])
        }
    }

    /// Запись ограничения; `reason` — причина принятого или `None` для живого.
    fn limitation(self, slug: &str, reason: Option<&str>) -> String {
        let (work, core) = (self.work, self.core);
        let section = reason.map_or_else(String::new, |reason| {
            format!(
                "; status: {work}::LimitationStatus::Accepted({core}::NonEmptyStr::new({reason:?}))"
            )
        });
        format!(
            "{work}::limitation!({slug:?},\n    title: {core}::NonEmptyStr::new(\"Ограничение\"),\n    \
             violated: {core}::NonEmptyStr::new(\"Расхождение\"){section}\n);\n"
        )
    }

    /// Запись снятого ограничения: статус Resolved называет работу путём к её
    /// константе, как порождает скан, — не конструктором.
    fn resolved(self, slug: &str, work_slug: &str) -> String {
        let (work, core) = (self.work, self.core);
        let ident = work_slug.replace('-', "_");
        format!(
            "{work}::limitation!({slug:?},\n    title: {core}::NonEmptyStr::new(\"Ограничение\"),\n    \
             violated: {core}::NonEmptyStr::new(\"Расхождение\");\n    \
             status: {work}::LimitationStatus::Resolved(crate::work::{ident})\n);\n"
        )
    }

    /// Работа-спецификация: запись, на которую может ссылаться снятое ограничение.
    fn plain_work(self, slug: &str) -> String {
        let (work, core) = (self.work, self.core);
        format!(
            "use crate::taxonomy::Subsystem;\nuse {core}::{{taxon, BlastRadius, NonEmptyStr}};\n\
             use {work}::WorkOrigin;\n\
             {work}::work!({slug:?}, title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n    \
             origin: WorkOrigin::Specification(crate::rfc::rfc_x),\n    \
             taxon: taxon!(Subsystem, Core), radius: BlastRadius::Crate, \
             outcome: NonEmptyStr::new(\"Исход\"),);\n"
        )
    }

    /// Работа Divergence, ссылающаяся на ограничение.
    fn divergence(self, slug: &str, limitation: &str) -> String {
        let (work, core) = (self.work, self.core);
        let ident = limitation.replace('-', "_");
        format!(
            "use crate::taxonomy::Subsystem;\nuse {core}::{{taxon, BlastRadius, NonEmptyStr}};\n\
             use {work}::WorkOrigin;\n\
             {work}::work!({slug:?}, title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n    \
             origin: WorkOrigin::Divergence {{ specification: crate::rfc::rfc_x, \
             limitation: crate::limitation::{ident} }},\n    \
             taxon: taxon!(Subsystem, Core), radius: BlastRadius::Crate, \
             outcome: NonEmptyStr::new(\"Исход\"),);\n"
        )
    }
}

/// Реестр формы `form` с ограничениями и работами Divergence: (slug, причина) и (slug работы,
/// slug ограничения).
fn registry(
    form: Form,
    case: &str,
    limitations: &[(&str, Option<&str>)],
    works: &[(&str, &str)],
) -> std::path::PathBuf {
    let root = form.fixture(case);
    let registry = root.join("registry");
    for (slug, reason) in limitations {
        fs::write(
            registry.join(format!("limitation/{slug}.rs")),
            form.limitation(slug, *reason),
        )
        .expect("ограничение записано");
    }
    for (slug, limitation) in works {
        fs::write(
            registry.join(format!("work/{slug}.rs")),
            form.divergence(slug, limitation),
        )
        .expect("работа записана");
    }
    root
}

fn builds(root: &Path) -> String {
    let built = cargo_build(GROUP, root);
    assert!(built.status.success(), "{}", stderr(&built));
    stderr(&built)
}

fn refused(root: &Path) -> String {
    let built = cargo_build(GROUP, root);
    assert!(
        !built.status.success(),
        "реестр собрался, а должен был отказать"
    );
    stderr(&built)
}

const NOT_DECLARED: &str = "a limitation is not declared by a Divergence work";
const ONE_STATE: &str = "a record has one state, drop the work or change the status";

/// Сообщение отказа о двух состояниях, называющее ограничение `slug`.
fn two_states(slug: &str) -> String {
    format!("the limitation {slug} is accepted (status: LimitationStatus::Accepted(…)) and a live Divergence work declares it")
}

/// Принятое ограничение без работы Divergence собирается: заглушка-работа не нужна.
fn an_accepted_limitation_builds_without_a_work(form: Form) {
    let root = registry(
        form,
        "accepted-alone",
        &[("l-x", Some("принято: не чиним"))],
        &[],
    );
    builds(&root);
}

/// Снятое ограничение без объявляющей работы собирается: его состояние называет
/// запись, а требование к приземлению названной работы вводит храповик свёртки
/// журнала отдельной работой — до него сборка состояния не судит. Ссылка — путь
/// к константе работы: записи без такой константы реестр не собирает.
fn a_resolved_limitation_builds_without_a_work(form: Form) {
    let root = form.fixture("resolved-alone");
    fs::write(
        root.join("registry/limitation/l-fixed.rs"),
        form.resolved("l-fixed", "w-fix"),
    )
    .expect("ограничение записано");
    fs::write(
        root.join("registry/work/w-fix.rs"),
        form.plain_work("w-fix"),
    )
    .expect("работа записана");
    builds(&root);
}

/// Ограничение без причины и без работы отказывает, как раньше: старое утверждение цело.
fn a_plain_limitation_without_a_work_is_refused_as_before(form: Form) {
    let root = registry(form, "plain-alone", &[("l-x", None)], &[]);
    let text = refused(&root);
    assert!(text.contains(NOT_DECLARED), "{text}");
    assert!(!text.contains(ONE_STATE), "{text}");
}

/// Причина вместе с живой работой Divergence — отказ, называющий состояние и ограничение: работа
/// запланирована (в журнале её нет) или начата. Старое утверждение при этом выполнено (работа
/// есть), отказывает именно новое. Рядом принятое ограничение без работы: в сообщении названо то,
/// что нарушает, а не соседнее.
fn an_accepted_limitation_with_a_live_divergence_work_is_refused(form: Form) {
    for (case, started) in [("accepted-planned", false), ("accepted-started", true)] {
        let root = registry(
            form,
            case,
            &[
                ("l-x", Some("принято: не чиним")),
                ("l-z", Some("принято: тоже не чиним")),
            ],
            &[("w-div", "l-z")],
        );
        if started {
            journal_event(&root, "w-div", "started");
        }
        let text = refused(&root);
        assert!(text.contains(&two_states("l-z")), "{case}: {text}");
        assert!(text.contains(ONE_STATE), "{case}: {text}");
        assert!(!text.contains(&two_states("l-x")), "{case}: {text}");
        assert!(!text.contains(NOT_DECLARED), "{case}: {text}");
    }
}

/// Контроль: ограничение без причины с работой Divergence собирается, как прежде.
fn a_plain_limitation_with_a_divergence_work_builds(form: Form) {
    let root = registry(
        form,
        "plain-declared",
        &[("l-x", None)],
        &[("w-div", "l-x")],
    );
    builds(&root);
}

/// Принятое рядом с объявленным: оба состояния живут в одном реестре, и каждое судится само
/// по себе; принятое не прячет необъявленное непринятое.
fn accepted_and_declared_limitations_live_side_by_side(form: Form) {
    let both = registry(
        form,
        "side-by-side",
        &[("l-x", Some("принято: не чиним")), ("l-y", None)],
        &[("w-div", "l-y")],
    );
    builds(&both);
    let hidden = registry(
        form,
        "accepted-hides-nothing",
        &[("l-x", Some("принято: не чиним")), ("l-y", None)],
        &[],
    );
    let text = refused(&hidden);
    assert!(text.contains(NOT_DECLARED), "{text}");
}

/// Событие журнала о работе: `started` или `abandoned`.
fn journal_event(root: &Path, work: &str, event: &str) {
    let journal = root.join("registry/journal.toml");
    let mut text = fs::read_to_string(&journal).expect("журнал читается");
    let reason = if event == "abandoned" {
        "reason = \"снята\"\n"
    } else {
        ""
    };
    text.push_str(&format!(
        "[[events]]\nevent = \"{event}\"\nwork = \"{work}\"\nat = \"2026-10-09T11:00:00Z\"\n{reason}"
    ));
    fs::write(&journal, text).expect("журнал записан");
}

/// Снятая работа Divergence принятию не мешает: путь проекта — решили не чинить, сняли заглушку,
/// приняли ограничение. Файл снятой работы из реестра не убрать, пока журнал её называет, поэтому
/// сверка смотрит на состояние работы. Для ограничения без причины снятая работа объявляет его,
/// как прежде, — старое утверждение состояния не смотрит.
fn an_abandoned_divergence_work_does_not_block_the_acceptance(form: Form) {
    let accepted = registry(
        form,
        "abandoned-accepted",
        &[("l-x", Some("принято: не чиним"))],
        &[("w-div", "l-x")],
    );
    journal_event(&accepted, "w-div", "abandoned");
    builds(&accepted);
    let plain = registry(
        form,
        "abandoned-plain",
        &[("l-x", None)],
        &[("w-div", "l-x")],
    );
    journal_event(&plain, "w-div", "abandoned");
    builds(&plain);
}

macro_rules! both_forms {
    ($($case:ident),* $(,)?) => {
        mod direct {
            use super::*;
            $(#[test] fn $case() { super::$case(DIRECT); })*
        }
        mod facade {
            use super::*;
            $(#[test] fn $case() { super::$case(FACADE); })*
        }
    };
}

both_forms!(
    an_accepted_limitation_builds_without_a_work,
    a_resolved_limitation_builds_without_a_work,
    a_plain_limitation_without_a_work_is_refused_as_before,
    an_accepted_limitation_with_a_live_divergence_work_is_refused,
    a_plain_limitation_with_a_divergence_work_builds,
    accepted_and_declared_limitations_live_side_by_side,
    an_abandoned_divergence_work_does_not_block_the_acceptance,
);

/// Порождённый `plan.rs` реестра без ограничений прежний: ни старого, ни нового утверждения.
#[test]
fn a_registry_without_limitations_gets_no_limitation_assertion() {
    let root = fixture(GROUP, "emit-none", None, &[]);
    let plan = emit(&root).expect("скан");
    assert!(!plan.contains("limitations_declared"), "{plan}");
    assert!(!plan.contains("accepted_limitation_unclaimed"), "{plan}");
}

/// Утверждения реестра с ограничениями: прежнее стоит дословно, и на каждое ограничение есть своё,
/// называющее его slug. Скан не разбирает значение поля, поэтому вывод один и для принятого, и для
/// обычного ограничения.
#[test]
fn the_old_assertion_stays_verbatim_and_each_limitation_gets_its_own() {
    let old = "const _: () = assert!(dacc_work::limitations_declared(ALL_LIMITATIONS, ALL_WORK), \
               \"dacc: a limitation is not declared by a Divergence work\");\n";
    let outputs: Vec<String> = [None, Some("принято: не чиним")]
        .iter()
        .map(|reason| {
            let root = registry(
                DIRECT,
                &format!("emit-{}", reason.is_some()),
                &[("l-x", *reason), ("l-y", *reason)],
                &[],
            );
            // Порождённый текст называет пути файлов реестра: корень у каждого свой.
            emit(&root)
                .expect("скан")
                .replace(&root.display().to_string(), "<root>")
        })
        .collect();
    assert_eq!(outputs[0], outputs[1]);
    let plan = &outputs[0];
    assert!(plan.contains(old), "прежнее утверждение дословно");
    assert!(!plan.contains("accepted_limitations_unclaimed"), "{plan}");
    let added: Vec<&str> = plan
        .lines()
        .filter(|line| line.contains("accepted_limitation_unclaimed"))
        .collect();
    assert_eq!(added.len(), 2, "{added:?}");
    for (line, slug) in added.iter().zip(["l-x", "l-y"]) {
        let ident = slug.replace('-', "_");
        assert!(
            line.contains(&format!(
                "dacc_work::accepted_limitation_unclaimed(&{ident}::LIMITATION, ALL_WORK, WORK_STATES)"
            )),
            "{line}"
        );
        assert!(line.contains(&two_states(slug)), "{line}");
    }
}

/// Режим фасада переписывает и новое имя: путь слоя в порождённом тексте — через `__layers`.
#[test]
fn the_facade_mode_rewrites_the_new_assertion_like_the_others() {
    let root = registry(DIRECT, "emit-facade", &[("l-x", None)], &[]);
    let out = root.join("out-facade");
    fs::create_dir_all(&out).expect("каталог выхода");
    dacc_scan::emit_registry_facade(&root.join("registry"), &[], &out).expect("скан фасада");
    let plan = fs::read_to_string(out.join("plan.rs")).expect("plan.rs порождён");
    assert!(
        plan.contains(
            "::dacc::__layers::dacc_work::accepted_limitation_unclaimed(&l_x::LIMITATION, ALL_WORK, WORK_STATES)"
        ),
        "{plan}"
    );
    assert!(
        !plan.contains(" dacc_work::accepted_limitation_unclaimed"),
        "{plan}"
    );
}
