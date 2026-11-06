use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-slice-state",
    title: NonEmptyStr::new("ls slice называет состояние среза из свёртки журнала"),
    slice: crate::slice::s_release_1_1_0_ready,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Исход среза s-access-modules (работа w-access-answers): ответы инструмента говорят факт, а не подстроку — счётчики всех стадий и честное состояние из журнала. Статус среза в ls сегодня читается doc_status текста записи, которого у среза нет: все 142 среза идут со статусом -, ls slice --status closed отвечает no records of kind slice при 139 закрытых срезах в свёртке журнала, и две команды слоя доступа расходятся об одном факте.") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Статус среза в ответах ls и show читает закрытие из свёртки журнала тем же знанием, что и map: закрытый срез называется closed, открытый — open, фильтр --status closed перечисляет закрытые срезы и только их. Тест на замороженном образце называет оба состояния и оба фильтра."),
);
