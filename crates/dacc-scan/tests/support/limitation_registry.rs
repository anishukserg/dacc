//! Реестр с ограничениями и работами в состояниях журнала для тестов храповика состояний
//! ограничений (работа w-1-1-0-limitation-ratchet): записи обеих форм реестра — прямой (слои
//! `dacc-*`) и на одном фасаде `dacc` — и события журнала, которые приводят работу в состояние.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]

use std::fs;
use std::path::{Path, PathBuf};

use super::facade_registry::facade_fixture;
use super::registry_build::{cargo_build, fixture, stderr};

/// Группа делит каталог сборки с тестом одного include: зависимости собираются один раз.
const GROUP: &str = "dacc-scan-one-include";

/// Форма реестра: пути слоёв в записях.
#[derive(Clone, Copy)]
pub(crate) struct Form {
    pub(crate) tag: &'static str,
    /// Крейт макросов записей и типов: `dacc_work` или `dacc`.
    pub(crate) work: &'static str,
    /// Крейт `NonEmptyStr`, `taxon!` и `BlastRadius`: `dacc_core` или `dacc`.
    pub(crate) core: &'static str,
}

pub(crate) const DIRECT: Form = Form {
    tag: "direct",
    work: "dacc_work",
    core: "dacc_core",
};

pub(crate) const FACADE: Form = Form {
    tag: "facade",
    work: "dacc",
    core: "dacc",
};

pub(crate) const FORMS: [Form; 2] = [DIRECT, FACADE];

/// Статус записи ограничения.
#[derive(Clone, Copy)]
pub(crate) enum Status {
    Live,
    Accepted,
    /// Снято работой с этим slug.
    Resolved(&'static str),
    /// Тип-тень (работа w-limitation-status-agreement): текст записи называет
    /// `LimitationStatus::Live`, а `mod LimitationStatus` в файле записи даёт
    /// компилятору принятое.
    ShadowedLive,
    /// Принято, а заголовок — сырая строка с нечётным числом `"`: честная запись, которую лексика
    /// записи обязана прочитать, не сбив чтение статуса, стоящего после заголовка.
    AcceptedRawTitle,
    /// Значение не из трёх литеральных форм: `status: HIDDEN`, где `HIDDEN` — принятое. Класс
    /// не Live нарочно: ошибочное утверждение нечитаемой записи как Live уронило бы сборку.
    Hidden,
}

/// Происхождение работы.
#[derive(Clone, Copy)]
pub(crate) enum Origin {
    /// Divergence, объявляющая ограничение с этим slug.
    Divergence(&'static str),
    Defect,
    Specification,
}

/// Состояние работы в журнале: свёртка событий, а не поле записи.
#[derive(Clone, Copy)]
pub(crate) enum State {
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
                let gate = format!("gate = \"commit\"\ntree = \"{TREE}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n");
                let landed = format!("commit = \"self\"\ntree = \"{TREE}\"\n");
                started + &event("gate", work, &gate) + &event("landed", work, &landed)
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

/// Запись ограничения реестра.
pub(crate) struct Limitation(pub(crate) &'static str, pub(crate) Status);

/// Запись работы реестра: slug, происхождение и состояние в журнале.
pub(crate) struct Work(pub(crate) &'static str, pub(crate) Origin, pub(crate) State);

impl Form {
    fn fixture(self, case: &str) -> PathBuf {
        let tag = format!("{}-{case}", self.tag);
        if self.work == "dacc" {
            facade_fixture(GROUP, &tag)
        } else {
            fixture(GROUP, &tag, None, &[])
        }
    }

    fn limitation(self, item: &Limitation) -> String {
        let (work, core) = (self.work, self.core);
        let mut prelude = String::new();
        // Заголовок стоит ДО статуса: сырая строка с нечётным числом `"` в нём сдвинула бы чётность
        // кавычек разбора и испортила бы чтение статуса, если бы лексика не знала сырых строк.
        let title = if matches!(item.1, Status::AcceptedRawTitle) {
            "r#\"Кавычка \" в заголовке\"#"
        } else {
            "\"Ограничение\""
        };
        let section = match item.1 {
            Status::Live => String::new(),
            Status::ShadowedLive => {
                prelude = format!(
                    "#[allow(non_snake_case, non_upper_case_globals)]\nmod LimitationStatus {{\n    \
                     pub(super) const Live: {work}::LimitationStatus =\n        \
                     {work}::LimitationStatus::Accepted({core}::NonEmptyStr::new(\"тень\"));\n}}\n"
                );
                ";\n    status: LimitationStatus::Live".to_owned()
            }
            Status::Hidden => {
                prelude = format!(
                    "const HIDDEN: {work}::LimitationStatus =\n    {work}::LimitationStatus::Accepted({core}::NonEmptyStr::new(\"скрыто\"));\n"
                );
                ";\n    status: HIDDEN".to_owned()
            }
            Status::Accepted | Status::AcceptedRawTitle => format!(
                ";\n    status: {work}::LimitationStatus::Accepted({core}::NonEmptyStr::new(\"не чиним\"))"
            ),
            // Статус называет работу путём к её константе, как порождает скан.
            Status::Resolved(by) => format!(
                ";\n    status: {work}::LimitationStatus::Resolved(crate::work::{})",
                by.replace('-', "_")
            ),
        };
        format!(
            "{prelude}{work}::limitation!({slug:?},\n    title: {core}::NonEmptyStr::new({title}),\n    \
             violated: {core}::NonEmptyStr::new(\"Расхождение\"){section}\n);\n",
            slug = item.0
        )
    }

    fn work(self, item: &Work) -> String {
        let (work, core) = (self.work, self.core);
        let origin = match item.1 {
            Origin::Divergence(limitation) => format!(
                "WorkOrigin::Divergence {{ specification: crate::rfc::rfc_x, \
                 limitation: crate::limitation::{} }}",
                limitation.replace('-', "_")
            ),
            Origin::Defect => "WorkOrigin::Defect { specification: crate::rfc::rfc_x, \
                               violated: NonEmptyStr::new(\"Нарушенное\") }"
                .to_owned(),
            Origin::Specification => "WorkOrigin::Specification(crate::rfc::rfc_x)".to_owned(),
        };
        format!(
            "use crate::taxonomy::Subsystem;\nuse {core}::{{taxon, BlastRadius, NonEmptyStr}};\n\
             use {work}::WorkOrigin;\n\
             {work}::work!({slug:?}, title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n    \
             origin: {origin},\n    \
             taxon: taxon!(Subsystem, Core), radius: BlastRadius::Crate, \
             outcome: NonEmptyStr::new(\"Исход\"),);\n",
            slug = item.0
        )
    }
}

/// Реестр формы `form` с ограничениями и работами, и события работ в журнале.
pub(crate) fn registry(
    form: Form,
    case: &str,
    limitations: &[Limitation],
    works: &[Work],
) -> PathBuf {
    let root = form.fixture(case);
    let registry = root.join("registry");
    for item in limitations {
        fs::write(
            registry.join(format!("limitation/{}.rs", item.0)),
            form.limitation(item),
        )
        .expect("ограничение записано");
    }
    let journal = registry.join("journal.toml");
    let mut text = fs::read_to_string(&journal).expect("журнал читается");
    for item in works {
        fs::write(
            registry.join(format!("work/{}.rs", item.0)),
            form.work(item),
        )
        .expect("работа записана");
        text.push_str(&item.2.events(item.0));
    }
    fs::write(&journal, text).expect("журнал записан");
    root
}

pub(crate) fn builds(form: Form, root: &Path) {
    let built = cargo_build(GROUP, root);
    assert!(built.status.success(), "{}: {}", form.tag, stderr(&built));
}

pub(crate) fn refused(form: Form, root: &Path) -> String {
    let built = cargo_build(GROUP, root);
    assert!(
        !built.status.success(),
        "{}: реестр собрался, а должен был отказать",
        form.tag
    );
    stderr(&built)
}
