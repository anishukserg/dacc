use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-tool-tree-compat",
    title: NonEmptyStr::new("Инструмент новее дерева работает в пределах major"),
    slice: crate::slice::s_release_compat,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Сверка версии отказывает только дереву новее инструмента и дереву другого major. Инструмент не пишет в журнал поле, которого закреплённая версия не читает, а новый отказ калитки судит дерево только при закреплении не ниже своей версии; реестр образца w-records-frozen-form с закреплением старше инструмента проходит команды работы и калитку, и тест это держит."),
);
