use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-tree",
    title: NonEmptyStr::new("Остальное дерево свободно от имён закрытых проектов, кроме границы"),
    slice: crate::slice::s_1_1_0_private_names,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Файлы дерева, кроме пакетов крейтов (их очищает w-names-shipped), не содержат имён закрытых проектов владельца — пилотов A, B, C, E и инструмента D, — кроме трёх идентификаторов границы решения 81 (s-nerpa-pilot-doc, w-nerpa-pilot-doc, s-pilot-angarabase) и их форм пути; совпадение судится по общему началу имён пилотов A, C и E, поэтому сокращённые формы (одно это начало в именах членов и крейтов, в id правил и в именах переменных) заменены так же, как полные имена; имя пилота E в заголовке среза s-pilot-adoption, в решениях 63 и 66 и в doc/slice/s-one-commit-work.md заменено алиасом; чистятся тексты записей реестра (решения, срезы, работы, ограничения, обращения, переходы, ревью), сайт site/src, порождаемый из них командой экспорта, CHANGELOG.md, DACC.md, README, руководство перехода doc/upgrade/GUIDE.md, tools и .cargo; id темы заимствования у пилота A, который журнал не называет, переименован вместе со ссылками пяти срезов; журнал и идентификаторы в нём не тронуты."),
);
