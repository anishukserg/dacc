use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-journal-rollback",
    title: NonEmptyStr::new("Сбой коммита журнала оставлял след в индексе"),
    violated: NonEmptyStr::new(
        "Запись журнала транзакционна: отказ коммита возвращает и файл, и индекс git в прежнее состояние, а конкуренция за лок коротко ждёт и только потом отказывает кодом причины."
    );
    status: LimitationStatus::Resolved(crate::work::w_journal_transaction)
);
