use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-build-tooling",
    title: NonEmptyStr::new("sccache, профили сборки и cargo-sweep в проекте"),
    slice: crate::slice::s_build_tooling,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("Локальное ускорение сборки и сжатие target/ перед переносом на /home/dev: кэш компилятора sccache, снижение debuginfo зависимостей, откат устаревших артефактов cargo-sweep.") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Профили Cargo.toml снижают debuginfo зависимостей и выносят отладочную информацию; sccache пишет кэш в /home/dev/sccache; CONTRIBUTING.md описывает sccache и cargo-sweep."),
);
