use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-release-check",
    title: NonEmptyStr::new("Проверка выпуска: скрипт tools/release/check и раздел CONTRIBUTING"),
    slice: crate::slice::s_1_1_0_release,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("решение владельца D-004.7: проверки выпуска собираются в один скрипт, а не держатся в памяти сопровождающего") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("скрипт tools/release/check (не команда dacc) и раздел о выпуске в CONTRIBUTING: semver-checks против прошлого выпуска (1.1: каждая проваленная проверка названа в Upgrade notes; с 1.2 — чисто); `cargo publish --workspace --dry-run`; имена закрытых проектов в упакованных файлах; дата раздела CHANGELOG — дата выпуска; изменения proc-macro крейтов с прошлого выпуска описаны в CHANGELOG. Строка про Measure в Upgrade notes исправлена; все шаги зелёные на коммите выпуска."),
);
