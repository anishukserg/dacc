use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-changelog-0-5-1",
    title: NonEmptyStr::new("CHANGELOG.md с заметками к 0.5.1"),
    slice: crate::slice::s_release_0_5_1,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new(
            "CHANGELOG пишется вручную до порождения из реестра upgrade!: потребитель видит, что нового в 0.5.1 и что менять в контракте команд"
        ),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "CHANGELOG.md с секцией 0.5.1: journal import приземляет только подтверждённое, revert проходит форму темы, инструмент сверяет версию с деревом, RedBefore доказывает тест, slice close держит обязательства; библиотечной миграции нет, шаги контракта — из upgrade!."
    ),
);
