use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-e2e-warm-target",
    title: NonEmptyStr::new("e2e-тесты: общий прогретый каталог сборки под блокировкой, лёгкий ярус на промежуточных коммитах"),
    slice: crate::slice::s_1_2_0_test_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Тесты, собирающие временный проект с нуля, делят прогретый каталог сборки под блокировкой. Промежуточные коммиты e2e идут на лёгком ярусе временного проекта. В сдаче — время трёх e2e (init_e2e, toil_landing_e2e, tool_tree_compat_e2e) до и после."),
);
