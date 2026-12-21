use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-module-cycles-small",
    title: NonEmptyStr::new("Разрыв малых циклов модулей: event↔event_parse, config↔git и optional↔schema"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Разорваны три цикла: event↔event_parse (dacc-journal), config↔git (dacc-cli) и optional↔schema (dacc-work: функция limitation_status_class из optional.rs переходит в schema.rs); строки этих шести модулей удалены из базы циклов тем же коммитом; поведение и публичный API не изменились, semver-checks чистый; каждый цикл разорван по смыслу — в одну из сторон пары, и из нового модуля к прежним, не остаётся связи ни `use`, ни путём `crate::<модуль>::` или `super::<модуль>::` (перенос `use` в путь цикл не разрывает, l-cycles-use-edges)"),
);
