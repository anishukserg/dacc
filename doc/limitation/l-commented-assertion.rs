use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-commented-assertion",
    title: NonEmptyStr::new("Порождённое утверждение попало в комментарий"),
    violated: NonEmptyStr::new(
        "Каждое утверждение, порождённое сканом, исполняется компилятором: ни одно не оказывается внутри комментария."
    );
    status: LimitationStatus::Resolved(crate::work::w_generated_assert_line)
);
