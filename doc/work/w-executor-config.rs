use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-executor-config",
    title: NonEmptyStr::new("Исполнитель и автоопределение RedBefore"),
    slice: crate::slice::s_one_commit_work,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Профиль исполнителя берётся из git config dacc.executor, DACC_EXECUTOR перекрывает; без --red-before для дефекта land находит тесты, добавленные или изменённые коммитом и падающие на родителе, и делает их доказательством; тесты на оба пути."
    ),
);
