use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-commit-ergonomics",
    title: NonEmptyStr::new("Коммит с -m и путями по умолчанию"),
    slice: crate::slice::s_agent_output,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_064),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "commit и work done принимают -m; без путей берут изменённые отслеживаемые файлы, неотслеживаемые — только названные; вложенный репозиторий в путях — отказ с причиной; тест на случайный каталог рабочей копии."
    ),
);
