use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-agent-robustness",
    title: NonEmptyStr::new(
        "Чтение машинного контракта и параллельной работы: отказы, очередь, разбор записей"
    ),
    angle: NonEmptyStr::new(
        "Устойчивость автономного агента: что видит парсер при отказе, что происходит с очередью на дефектной записи и при пересечении процессов, и доверяет ли разбор форме записи."
    ),
    work: crate::work::w_machine_refusals,
    reviewer: Reviewer::Profile(crate::admission::a_maintainer),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Отказы work-команд в --format json отвечали текстом WORK REFUSED, а не dacc-error с legitimate — парсер агента получал невалидный json; work next --format xml молча отвечал текстом, и CONTRACT в help не объявлял xml у map и where — объявлены l-machine-refusals и устранены работой w-machine-refusals."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Допуск вставал на дефектной записи: кандидат без таксона ронял всю команду отказом subsystem-not-read вместо пропуска к следующей работе — устраняется работой w-machine-refusals."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Разбор доверял форме: вложенный блочный комментарий /* /* */ */ обрывался на первом */, строка читала \\n как n, а упоминание документа в комментарии работы давало фантомную связь в where и refs — объявлены l-form-not-trusted и устранены работой w-record-parsing-hardening."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Откат события при отказе коммита восстанавливал файл журнала, но оставлял его в staged-индексе git, и лок журнала отвечал отказом без ожидания — объявлены l-journal-rollback и устранены работой w-journal-transaction."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Заморозка baseline допускала люфт: файл, упавший со 1331 до 900 строк, держал лимит 1331 и позволял раздуться обратно — объявлено l-ratchet-slack и устранено работой w-ratchet-tight."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Опровергнуто разбором кода: ветка if code != 0 в work next живая — record_and_commit_under_lock возвращает Ok(код git), а не Err; свёртка журнала сортирует события по времени сама, и порядок дозаписи каталога истории fold не ломает."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
    ],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 10, 2),
);
