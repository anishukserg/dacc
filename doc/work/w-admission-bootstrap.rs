use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-admission-bootstrap",
    title: NonEmptyStr::new("Начальное утверждение прав при переходе"),
    slice: crate::slice::s_pilot_transition,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Проект, перешедший по записям обновления, приземляет работы: путь утверждения прав выполним (решение 61, запись u-0-7-0-admission-approved-through).") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Проект без ключа admission_approved_through в истории приземляет одну начальную работу правами из её собственного дерева: вводит отсечку и выдаёт loosen сопровождающему; событие помечено как начальное, повтор невозможен; переход пилота B с 0.6.0 приземляет работы; тесты на переход с 0.6.0 и с 0.5.2 без записей admission!."),
);
