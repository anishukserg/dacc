use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-anchor-forms",
    title: NonEmptyStr::new("Drift-индекс не считает тестовый файл под tests/ и с именем tests.rs"),
    slice: crate::slice::s_release_1_1_0_ready,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Гипотеза H1 решения 52 и исход среза s-supervision-findings: drift-индекс показывает только реальные осиротевшие якоря, тестовые фикстуры дрейфом не считаются. collect_anchors распознаёт одну форму тестового файла из трёх (только *_tests.rs), поэтому якорь-фикстура crates/dacc/tests/facade.rs называется дрейфом: cargo dacc drift и cargo dacc metrics отвечают 1 orphaned anchors на чистом дереве.") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Сбор якорей drift-индекса исключает тестовый файл любой из трёх форм, определённых CONTRIBUTING (каталог tests/, файл tests.rs, файл *_tests.rs), тем же предикатом, каким красный прогон узнаёт тестовый файл: якорь-фикстура crates/dacc/tests/facade.rs больше не называется дрейфом, cargo dacc drift отвечает no drift, а cargo dacc metrics печатает drift: 0 orphaned anchors; тест покрывает все три формы на временном репозитории."),
);
