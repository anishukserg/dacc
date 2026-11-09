use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-release-1-1-0",
    title: NonEmptyStr::new("Выпуск 1.1.0: руководство, CHANGELOG, исправленный шаг 1.0"),
    angle: NonEmptyStr::new("Прочитал прозу CHANGELOG, правки записей u-1-0-0-emit-registry-entry и u-1-1-0-toil-landed-radius, начало и правленые места GUIDE.md, сообщение сверки образца. Руководство написано по второму пробному переводу пилота B на копии: его отчёт и итоги я прочитал, сами шаги не повторял. Прогоны делал автор; после последней, текстовой, правки он прогнал только ярус коммита, полный ярус проведёт посадка."),
    work: crate::work::w_release_1_1_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("36598db3ed2145138bba143f6a19b0f06ee51935")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Шаг 1.0 emit-registry-entry всё ещё велел понижать радиус посаженных работ Toil и создавать пустые каталоги с .keep: после решения 75 и w-toil-landed-radius это неверно, и владелец, идущий по обязательным шагам, переписал бы 48 работ. Нашёл второй пробный перевод."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Три фразы записи исправлены, блок 1.0.0 в CHANGELOG перепорождён; руководство и запись toil-landed-radius больше не ссылаются на расхождение.") },
        },
        Finding {
            text: NonEmptyStr::new("В прозе выпуска не было решений 73 и 74, хотя 74 требует от проекта без gate_command поставить cargo-nextest. Нашёл автор."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Добавлены два пункта, сверенные с решениями.") },
        },
        Finding {
            text: NonEmptyStr::new("Руководство в разделе 11 честно называет мелкие помехи инструмента 1.1.0: совет unlanded-grant после начального приземления, next без исполнителя, номер в ошибке непрерывности, совет check_crate для прямой формы, work new без проверки записи среза, а также status, советующий work land до начального приземления."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято на выпуск: ни одна не блокирует перевод, у каждой в руководстве назван обход. Они остаются работой следующего выпуска.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
