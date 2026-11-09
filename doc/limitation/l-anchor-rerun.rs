use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-anchor-rerun",
    title: NonEmptyStr::new("Удаление якоря не ломает инкрементальную сборку"),
    violated: NonEmptyStr::new(
        "Документ перестаёт собираться в том же цикле сборки, в котором удалён код, на который он ссылается: скан якорей перезапускается при изменении любого сканируемого каталога."
    );
    status: LimitationStatus::Resolved(crate::work::w_anchor_rerun)
);
