use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-tree",
    title: NonEmptyStr::new("Остальное дерево свободно от имён закрытых проектов, кроме границы"),
    slice: crate::slice::s_1_1_0_private_names,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Файлы дерева, кроме пакетов крейтов (их очищает w-names-shipped), не содержат имён закрытых проектов владельца, кроме трёх идентификаторов границы решения 81 (s-nerpa-pilot-doc, w-nerpa-pilot-doc, s-pilot-angarabase) и их форм пути: тексты записей реестра (решения, срезы, работы, ограничения, обращения, переходы, ревью), сайт site/src, порождаемый из них командой экспорта, CHANGELOG.md, DACC.md, README, руководство перехода doc/upgrade/GUIDE.md, tools и .cargo; id темы заимствования у пилота A, который журнал не называет, переименован вместе со ссылками пяти срезов; журнал и идентификаторы в нём не тронуты."),
);
