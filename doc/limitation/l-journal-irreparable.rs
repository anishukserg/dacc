use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-journal-irreparable",
    title: NonEmptyStr::new("Повтор события в журнале неустраним без переписывания истории"),
    violated: NonEmptyStr::new(
        "Событие, ставшее ошибочным после слияния, отменяется дописанным событием void с причиной; файл журнала не переписывается, а отмена видна в истории (решение 57)."
    );
    status: LimitationStatus::Resolved(crate::work::w_journal_void)
);
