use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-close-forged-links",
    title: NonEmptyStr::new("w-close-forged-links"),
    violated: NonEmptyStr::new(
        "Ссылка на живое решение из позиции «замещённое» не компилируется."
    );
    status: LimitationStatus::Resolved(crate::work::w_close_forged_links)
);
