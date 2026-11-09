use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-import-invents-landings",
    title: NonEmptyStr::new("Импорт журнала читал любой коммит с трейлером как приземление"),
    violated: NonEmptyStr::new(
        "импорт не угадывает (решение 15): приземление из истории записывается только там, где его подтвердил человек — работа приземляется по явно названной работе и коммиту, а история без трейлера восстанавливается подтверждением, а не выводом"
    );
    status: LimitationStatus::Resolved(crate::work::w_import_attestation)
);
