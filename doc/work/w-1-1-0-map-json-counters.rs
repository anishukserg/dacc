use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-map-json-counters",
    title: NonEmptyStr::new("map в json называет показанное и полное число записей"),
    slice: crate::slice::s_release_1_1_0_ready,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Исход среза s-access-modules (работа w-access-answers): ответы инструмента говорят факт, а не подстроку — счётчики всех стадий, честное усечение с shown и total. У map XML-форма несёт shown и total, JSON-форма — только truncated: на собственном реестре json отвечал shown 14 из 520 молча, и два формата одной команды расходились в том, сколько они сказали.") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Ответ map --format json несёт поля shown и total наравне с xml и строкой усечения текста: показанное и полное число записей направлений, срезов и работ. Инвариант i-map-limit не тронут: ответ остаётся не выше 8192 байт, --full у map не появляется, MAP_LIMIT не меняется. Тест покрывает усечённый и полный ответы."),
);
