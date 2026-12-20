use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-limitation-status-agreement",
    title: NonEmptyStr::new("Статус ограничения, прочитанный из текста, сверяется со значением компилятора"),
    slice: crate::slice::s_1_2_0_limitation_agreement,
    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_003, limitation: crate::limitation::l_status_read_from_text },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Скан порождает по каждой записи ограничения утверждение, что класс статуса, прочитанный из текста, совпадает со значением, которое видит компилятор (const fn dacc_work::limitation_status_class): тип-тень и любое иное расхождение — ошибка сборки с slug записи; разбор формы живёт в dacc-scan и один на скан и слой доступа; нечитаемые записи не утверждаются и называются как прежде; ограничение l-status-read-from-text снимается записью Resolved в коммите посадки (cargo dacc work done w-limitation-status-agreement -- запись ограничения; работа w-divergence-landing)."),
);
