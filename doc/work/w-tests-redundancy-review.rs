use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-tests-redundancy-review",
    title: NonEmptyStr::new("Ревью тестов на избыточность и пересечения по описи, удаление и слияние с доказательствами"),
    slice: crate::slice::s_1_2_0_test_review,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Ревью по описи /home/dev/claude-tmp/dacc-agent/1.2/test-inventory.md (её готовит разведка). Пересекающиеся и избыточные тесты удаляются или сливаются, только если назван тест, который держит то же обещание. Тесты из red_before журнала не удаляются. В сдаче — список удалённых и слитых тестов с доказательствами, число тестов и время прогона до и после."),
);
