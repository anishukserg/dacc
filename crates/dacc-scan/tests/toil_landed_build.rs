//! Норма о радиусе Toil в настоящем реестре, собранном `cargo build` (дефект, работа
//! w-toil-landed-radius): работа с происхождением Toil не объявляет радиус выше Local, но норма
//! появилась позже, чем были посажены работы, и судит она ещё не посаженную работу — запланированную
//! или начатую. Посаженная, посаженная из истории и снятая работа норму не нарушает: прошлое она не
//! меняет, и проекту не нужно переписывать записи работ, которые уже в истории. Утверждения вычисляет
//! компилятор, поэтому проверка — сборка, и в обеих формах реестра: прямой (слои `dacc-*`) и на
//! одном фасаде `dacc`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};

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
    fn fixture(self, case: &str) -> PathBuf {
        let tag = format!("{}-{case}", self.tag);
        if self.work == "dacc" {
            facade_fixture(GROUP, &tag)
        } else {
            fixture(GROUP, &tag, None, &[])
        }
    }

    /// Запись работы: Toil или с решением в основании, с заданным радиусом.
    fn work(self, item: &Item) -> String {
        let (work, core) = (self.work, self.core);
        let origin = if item.toil {
            "WorkOrigin::Toil { justification: NonEmptyStr::new(\"Рутина\") }".to_owned()
        } else {
            "WorkOrigin::Decision(crate::adr::adr_direct_plan)".to_owned()
        };
        format!(
            "use crate::taxonomy::Subsystem;\nuse {core}::{{taxon, BlastRadius, NonEmptyStr}};\n\
             use {work}::WorkOrigin;\n\
             {work}::work!({slug:?}, title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n    \
             origin: {origin},\n    \
             taxon: taxon!(Subsystem, Core), radius: BlastRadius::{radius}, \
             outcome: NonEmptyStr::new(\"Исход\"),);\n",
            slug = item.slug,
            radius = item.radius,
        )
    }
}

/// Состояние работы в журнале: свёртка событий, а не поле записи.
#[derive(Clone, Copy, Debug)]
enum State {
    Planned,
    Started,
    Landed,
    LandedFromHistory,
    Abandoned,
}

const TREE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const COMMIT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// Событие журнала о работе с заданными полями после `at`.
fn event(kind: &str, work: &str, fields: &str) -> String {
    format!(
        "[[events]]\nevent = \"{kind}\"\nwork = \"{work}\"\nat = \"2026-10-09T11:00:00Z\"\n{fields}"
    )
}

impl State {
    /// События, которые приводят работу в это состояние; у запланированной их нет.
    fn events(self, work: &str) -> String {
        let started = event("started", work, "");
        match self {
            State::Planned => String::new(),
            State::Started => started,
            State::Landed => {
                let gate = event(
                    "gate",
                    work,
                    &format!(
                        "gate = \"commit\"\ntree = \"{TREE}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n"
                    ),
                );
                let landed = event(
                    "landed",
                    work,
                    &format!("commit = \"self\"\ntree = \"{TREE}\"\n"),
                );
                started + &gate + &landed
            }
            State::LandedFromHistory => event(
                "landed",
                work,
                &format!("commit = \"{COMMIT}\"\ntree = \"{TREE}\"\nevidence = \"history\"\n"),
            ),
            State::Abandoned => event("abandoned", work, "reason = \"снята\"\n"),
        }
    }
}

/// Работа реестра: slug, Toil ли она, радиус и состояние в журнале.
struct Item {
    slug: &'static str,
    toil: bool,
    radius: &'static str,
    state: State,
}

const fn toil(slug: &'static str, radius: &'static str, state: State) -> Item {
    Item {
        slug,
        toil: true,
        radius,
        state,
    }
}

/// Работа не Toil: основание — решение.
const fn other(slug: &'static str, radius: &'static str, state: State) -> Item {
    Item {
        slug,
        toil: false,
        radius,
        state,
    }
}

/// Реестр формы `form` с работами `items` и их событиями в журнале.
fn registry(form: Form, case: &str, items: &[Item]) -> PathBuf {
    let root = form.fixture(case);
    let registry = root.join("registry");
    let journal = registry.join("journal.toml");
    let mut text = fs::read_to_string(&journal).expect("журнал читается");
    for item in items {
        fs::write(
            registry.join(format!("work/{}.rs", item.slug)),
            form.work(item),
        )
        .expect("работа записана");
        text.push_str(&item.state.events(item.slug));
    }
    fs::write(&journal, text).expect("журнал записан");
    root
}

fn builds(form: Form, root: &Path) -> String {
    let built = cargo_build(GROUP, root);
    assert!(built.status.success(), "{}: {}", form.tag, stderr(&built));
    stderr(&built)
}

fn refused(form: Form, root: &Path) -> String {
    let built = cargo_build(GROUP, root);
    assert!(
        !built.status.success(),
        "{}: реестр собрался, а должен был отказать",
        form.tag
    );
    stderr(&built)
}

/// Сообщение отказа, называющее работу `ident`: имя в нём с подчёркиваниями, как у константы.
fn declares_above_local(ident: &str) -> String {
    format!("dacc: the Toil work {ident} declares a radius above Local")
}

/// Посаженная работа Toil с радиусом Crate собирается: норма пришла позже, чем она была посажена, и
/// проект не переписывает запись, которая уже в истории. Название теста — доказательство
/// `--red-before` дефекта: до починки реестр с такой записью не собирался.
#[test]
fn a_landed_toil_work_with_a_crate_radius_builds() {
    for form in [DIRECT, FACADE] {
        let root = registry(
            form,
            "landed-red",
            &[toil("w-routine", "Crate", State::Landed)],
        );
        builds(form, &root);
    }
}

/// Все три состояния «после»: посаженная, посаженная из истории и снятая работа Toil с радиусом
/// Crate собираются рядом друг с другом; рядом же запланированная работа Toil с радиусом Local и
/// запланированная работа не Toil с радиусом Crate — их норма не трогает.
fn every_settled_state_builds_beside_the_untouched(form: Form) {
    let root = registry(
        form,
        "settled",
        &[
            toil("w-landed", "Crate", State::Landed),
            toil("w-history", "Crate", State::LandedFromHistory),
            toil("w-abandoned", "Crate", State::Abandoned),
            toil("w-local", "Local", State::Planned),
            other("w-decision", "Crate", State::Planned),
        ],
    );
    builds(form, &root);
}

/// Запланированная и начатая работа Toil с радиусом Crate отказывают, как раньше, и сообщение
/// называет именно её: посаженные и непротиворечащие работы рядом в нём не названы.
fn an_unsettled_toil_work_above_local_is_refused_and_named(form: Form) {
    for (case, state) in [("planned", State::Planned), ("started", State::Started)] {
        let root = registry(
            form,
            case,
            &[
                toil("w-landed", "Crate", State::Landed),
                toil("w-unsettled", "Crate", state),
                toil("w-local", "Local", state),
                other("w-decision", "Crate", state),
            ],
        );
        let text = refused(form, &root);
        assert!(text.contains("E0080"), "{case}: {text}");
        assert!(
            text.contains(&declares_above_local("w_unsettled")),
            "{case}: {text}"
        );
        for neighbour in ["w_landed", "w_local", "w_decision"] {
            assert!(
                !text.contains(&declares_above_local(neighbour)),
                "{case}: {neighbour}: {text}"
            );
        }
    }
}

/// Одна и та же запись решается состоянием, а не словами в ней: запланированная работа Toil с
/// радиусом Crate отказывает, а с событиями приземления в журнале собирается.
fn only_the_journal_state_turns_the_refusal_into_a_build(form: Form) {
    let planned = registry(
        form,
        "turn-planned",
        &[toil("w-routine", "Crate", State::Planned)],
    );
    let text = refused(form, &planned);
    assert!(text.contains(&declares_above_local("w_routine")), "{text}");
    let landed = registry(
        form,
        "turn-landed",
        &[toil("w-routine", "Crate", State::Landed)],
    );
    builds(form, &landed);
}

/// Работа Toil с радиусом Local и работа другого происхождения с радиусом Crate собираются в любом
/// состоянии: норма их не касается.
fn works_the_norm_does_not_cover_build_in_every_state(form: Form) {
    let root = registry(
        form,
        "untouched",
        &[
            toil("w-local-planned", "Local", State::Planned),
            toil("w-local-started", "Local", State::Started),
            toil("w-local-landed", "Local", State::Landed),
            other("w-crate-planned", "Crate", State::Planned),
            other("w-crate-started", "Crate", State::Started),
            other("w-crate-abandoned", "Crate", State::Abandoned),
        ],
    );
    builds(form, &root);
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
    every_settled_state_builds_beside_the_untouched,
    an_unsettled_toil_work_above_local_is_refused_and_named,
    only_the_journal_state_turns_the_refusal_into_a_build,
    works_the_norm_does_not_cover_build_in_every_state,
);

/// Утверждение на каждую работу, называющее её, читает состояния журнала; старое утверждение, не
/// знавшее состояний, в порождённом плане реестра больше не стоит.
#[test]
fn each_work_gets_its_own_state_aware_assertion() {
    let root = registry(
        DIRECT,
        "emit-direct",
        &[
            toil("w-routine", "Crate", State::Landed),
            other("w-decision", "Crate", State::Planned),
        ],
    );
    let plan = emit(&root).expect("скан");
    for ident in ["w_routine", "w_decision", "w_x"] {
        let line = format!(
            "const _: () = assert!(dacc_work::toil_radius_settled(&{ident}::WORK, WORK_STATES), \
             \"{}\");",
            declares_above_local(ident)
        );
        assert!(plan.contains(&line), "{line}\n{plan}");
    }
    assert!(!plan.contains("toil_within_local_radius"), "{plan}");
}

/// Режим фасада переписывает и новое имя: путь слоя в порождённом тексте — через `__layers`.
#[test]
fn the_facade_mode_rewrites_the_new_assertion_like_the_others() {
    let root = registry(
        DIRECT,
        "emit-facade",
        &[toil("w-routine", "Local", State::Planned)],
    );
    let out = root.join("out-facade");
    fs::create_dir_all(&out).expect("каталог выхода");
    dacc_scan::emit_registry_facade(&root.join("registry"), &[], &out).expect("скан фасада");
    let plan = fs::read_to_string(out.join("plan.rs")).expect("plan.rs порождён");
    assert!(
        plan.contains(
            "::dacc::__layers::dacc_work::toil_radius_settled(&w_routine::WORK, WORK_STATES)"
        ),
        "{plan}"
    );
    assert!(!plan.contains(" dacc_work::toil_radius_settled"), "{plan}");
    assert!(!plan.contains("toil_within_local_radius"), "{plan}");
}
