use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-upgrade-action",
    title: NonEmptyStr::new("Запись upgrade говорит, нужно ли действие"),
    slice: crate::slice::s_release_compat,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Запись upgrade! несёт признак действия; записи 1.0 и 1.1 размечены им. cargo dacc upgrade показывает обязательные записи с текстом how, остальные одной строкой, и ответ укладывается в потолок читающих команд. Текст how записей 1.1 сокращён до 900 байт, и это проверяется. Для перехода с 0.6.0 на 1.1 назван список обязательных действий."),
);
