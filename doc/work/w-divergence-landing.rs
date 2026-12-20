use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-divergence-landing",
    title: NonEmptyStr::new("Посадка работы Divergence снимает её ограничение тем же коммитом"),
    slice: crate::slice::s_1_2_0_limitation_agreement,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Храповик ADR-2026-078 снимает ограничение записью Resolved(w) приземлённой работы Divergence, а посадить такую работу нельзя: полная калитка посадки собирает реестр по журналу без её посадки (Resolved даёт ResolvedByUnlandedWork), а хук коммита посадки — с посадкой (Live даёт LiveYetAWorkLanded).") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Полная калитка посадки (work done и work land) работы Divergence или Defect собирает реестр по журналу выгруженного дерева с наложенными предварительными событиями посадки (прочие работы судятся по дереву без посадки: норма Toil выше Local не обходится): работа Divergence приземляется коммитом, в котором её ограничение становится Resolved(w), и хук коммита посадки сворачивает тот же итог; накладка живёт только в каталоге калитки, обычный коммит с Resolved неприземлённой работы по-прежнему отказывает; сквозной тест посадки Divergence со снятием ограничения в том же коммите красный на родителе; upgrade с действием None."),
);
