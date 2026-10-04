use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-board",
    title: NonEmptyStr::new("Команды внедрения: board, drift, conformance и survey"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "board отвечает из реестра начатыми работами, drift — якорями без ссылающихся документов, conformance — счётчиком по подсистемам, survey — обследованием проекта; без предмета — отдельный ответ, а не пустой успех."
    ),
);
