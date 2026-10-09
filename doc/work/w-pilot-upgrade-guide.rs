use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pilot-upgrade-guide",
    title: NonEmptyStr::new("Руководство перехода пилотов с 0.5.2"),
    slice: crate::slice::s_pilot_adoption,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_044),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc upgrade 0.5.2 <выпуск> печатает полный список шагов; руководство называет замены пилотских расширений: xtask lint → rule!, зеркала инструкций → emit all, proposal и таблицы → intake!, ручные обязательства → obligation!; проверено переходом одного пилота в отдельной ветке."
    ),
);
