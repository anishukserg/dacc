use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-hook-false-ok",
    title: NonEmptyStr::new("Хук pre-commit печатает GATE OK при отказе калитки"),
    violated: NonEmptyStr::new(
        "Вердикт, который видит человек и агент, совпадает с вердиктом калитки: отказ внешней калитки печатается как GATE FAIL с шагом и кодом, а не как GATE OK (решение 22)."
    );
    status: LimitationStatus::Resolved(crate::work::w_hook_verdict_prose)
);
