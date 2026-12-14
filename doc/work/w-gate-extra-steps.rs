use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-extra-steps",
    title: NonEmptyStr::new("Добавочные шаги гейта: имя, команда, ярус commit|land|nightly, тайм-аут"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Гейт запускает добавочные шаги из dacc.toml по ярусам commit, land и nightly (nightly — отдельным флагом гейта); первая строка вывода шага — вердикт, вывод не больше 8 КБ; gate_command не изменился; ключи шагов и закреплённые версии инструментов защищены ручкой; тесты: шаг добавлен, шаг упал, тайм-аут, шаг чужого яруса и nightly не запускается"),
);
