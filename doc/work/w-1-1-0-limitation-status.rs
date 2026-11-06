use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-limitation-status",
    title: NonEmptyStr::new("Ограничение имеет статус: Live, Accepted или Resolved"),
    slice: crate::slice::s_release_1_1_0_ready,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_078),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Поле accepted записи limitation! заменено статусом LimitationStatus { Live, Accepted(NonEmptyStr), Resolved(WorkRef) }, по умолчанию Live: «принято и починено одновременно» невыразимо типом, у записи одно состояние. Команды слоя доступа называют все три состояния без прочерка; запись перехода учит потребителя новой форме; руководство перехода честно называет, что его репетиция прошла на форме до решения. Шаги перехода именуются u-1-1-0-* (выпуск остаётся 1.1.0)."),
);
