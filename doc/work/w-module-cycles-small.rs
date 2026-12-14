use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-module-cycles-small",
    title: NonEmptyStr::new("Разрыв малых циклов модулей: event и event_parse в dacc-journal, config и git в dacc-cli"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Циклы event↔event_parse (dacc-journal) и config↔git (dacc-cli) разорваны; из базы циклов удалены строки этих четырёх модулей тем же коммитом; поведение и публичный API не изменились, semver-checks чистый"),
);
