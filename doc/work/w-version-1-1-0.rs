use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-version-1-1-0",
    title: NonEmptyStr::new("Версия 1.1.0 и правила по версии своего ввода"),
    slice: crate::slice::s_release_1_1_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Версия рабочего пространства — 1.1.0, а крейты DACC зависят друг от друга точной версией, поэтому закрепление фасада закрепляет и слои. Общая константа NEXT_RELEASE заменена версией ввода у каждого правила: поднятие версии больше не снимает с дерева правило, которое его уже судило, и тест держит это на коммите с закреплением ниже версии инструмента."),
);
