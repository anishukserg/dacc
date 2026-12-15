use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-tests-redundancy-review",
    title: NonEmptyStr::new("Ревью тестов на избыточность и пересечения по описи, удаление и слияние с доказательствами"),
    slice: crate::slice::s_1_2_0_test_review,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Ревью по описи /home/dev/claude-tmp/dacc-agent/1.2/test-inventory.md, проверенной чтением тел (test-review.md там же), и по разбору find-dup-defs (fdd-review.md там же, разделы 3, 6 и 7 «Тесты»: пять дублей к удалению, десять групп под таблицы). Удаление дубля — после мутации строки, которую он держит: оставшийся тест должен покраснеть. Пересекающиеся и избыточные тесты удаляются или сливаются, только если назван тест, который держит то же обещание. Тесты из red_before журнала не удаляются. В сдаче — список удалённых и слитых тестов с доказательствами, число тестов и время прогона до и после."),
);
