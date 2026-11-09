use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-journal-double-admission",
    title: NonEmptyStr::new("Две рабочие копии берут одну работу"),
    violated: NonEmptyStr::new(
        "Работа выдаётся одному исполнителю: захват виден всем рабочим копиям клона, и работа, захваченная другой копией, не выдаётся и не приземляется (решение 57)."
    );
    status: LimitationStatus::Resolved(crate::work::w_journal_claims)
);
