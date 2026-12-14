use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-ci-removal",
    title: NonEmptyStr::new("Снятие CI: workflow gate, coverage и mutation, плашки; документы без обещаний CI"),
    slice: crate::slice::s_1_2_0_no_ci,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_083),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("gate.yml, coverage.yml и mutation.yml сняты вместе с тестами ci_policy о них, проверка закрепления actions осталась для pages.yml; плашки README сняты; GUARANTEES.md, CONTRIBUTING.md, SECURITY.md, README.md и решения, требующие CI, описывают модель решения 83; ограничение «локальный обход хуков без серверной проверки» записано (l-no-server-check; l-ci-self-judging закрыто работой w-ci-hardening ранее); ссылки red_before журнала на тесты ci_policy читаются."),
);
