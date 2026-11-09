use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-toil-radius",
    title: NonEmptyStr::new("Toil не выходит за пределы Local"),
    violated: NonEmptyStr::new(
        "происхождение Toil объявляет «рутину», но радиус работы никак не ограничен: оправдание непустой строкой допускает тронуть публичный API без среза и решения"
    );
    status: LimitationStatus::Resolved(crate::work::w_toil_radius)
);
