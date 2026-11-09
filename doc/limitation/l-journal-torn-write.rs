use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-journal-torn-write",
    title: NonEmptyStr::new("Запись журнала не атомарна"),
    violated: NonEmptyStr::new(
        "Прерванная запись журнала не оставляет ни обрезанного файла, ни незакоммиченных событий, принимаемых за правду: запись — временный файл и замена переименованием, а незакоммиченный журнал — грязное состояние (решение 57)."
    );
    status: LimitationStatus::Resolved(crate::work::w_journal_atomic_write)
);
