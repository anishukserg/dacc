use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-clippy-driver-measure",
    title: NonEmptyStr::new("Обёртка clippy-driver — по замеру после ускорения тестов"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("По брифу штаба 2026-12-15 о линтах, на дереве после работ среза s-1-2-0-test-speed: по 3 прогона с обёрткой [build] rustc-workspace-wrapper = \"clippy-driver\" и без — cargo check после правки одного файла, холодный cargo check --workspace, полный прогон тестов как в калитке, пересборка тестов после правки одного файла; учтён pedantic = forbid крейта doc; хоть один замер дольше в 1,5 раза — обёртка не включается, иначе включается и clippy остаётся в одной проверке; в сдаче — числа и решение «включена» или «не включена, потому что …»"),
);
