use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-tools-prereq",
    title: NonEmptyStr::new("Тесты не зависят молча от установленных cargo-deny и cargo-nextest"),
    slice: crate::slice::s_1_2_0_no_ci,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_083),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Тесты, гоняющие полный ярус калитки во временном репозитории (admission_bootstrap и другие), подставляют cargo-deny, как подставляют nextest, и проходят без установленного cargo-deny; тесты, которым нужен настоящий nextest, без него отказывают одной строкой с именем инструмента; tools/agent/test до прогона называет недостающие инструменты; доказательство — прогон с CARGO_HOME без cargo-deny."),
);
