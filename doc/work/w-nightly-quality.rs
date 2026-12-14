use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-nightly-quality",
    title: NonEmptyStr::new("Покрытие и мутации — ночной ярус калитки через nextest"),
    slice: crate::slice::s_1_2_0_no_ci,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_083),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("dacc.toml описывает ночные шаги cargo llvm-cov nextest и cargo mutants --test-tool nextest с закреплёнными версиями; ночной прогон калитки их запускает и называет числа; сборки мутантов не идут в каталог сборки калитки — шаг мутантов получает свой каталог сборки или снимает CARGO_TARGET_DIR калитки, это проверено пробой и названо в README (находка второго круга ревью w-gate-extra-steps); порогов нет до замера; выполняется после w-gate-extra-steps."),
);
