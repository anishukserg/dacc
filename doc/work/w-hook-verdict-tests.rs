use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-hook-verdict-tests",
    title: NonEmptyStr::new("Хук коммита теряет tests и attacks в строке вердикта"),
    slice: crate::slice::s_1_2_0_hook_verdict,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Вердикт коммита называет профиль тестов и число исключённых бинарей (решение 84; README крейта: `GATE OK (…; tests: profile fast, skipped tests 0, binaries 20)`)") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("В дереве с инструментом (tools/-манифест) хук коммита печатает вердикт внешней калитки полностью: hook_verdict::prose_from_json (crates/dacc-cli/src/hook_verdict.rs) переносит из JSON части attacks и tests (профиль, skipped tests, binaries), как прямой `cargo dacc gate`. Тест, красный до правки: JSON вердикта с tests_profile — проза называет `tests: profile fast, skipped tests 0, binaries 20` и attacks."),
);
