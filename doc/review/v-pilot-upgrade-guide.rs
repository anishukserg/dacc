use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-pilot-upgrade-guide",
    title: NonEmptyStr::new("Ревью руководства перехода пилотов с 0.5.2"),
    angle: NonEmptyStr::new(
        "Хватает ли агенту вывода upgrade и руководства, чтобы перевести реальный проект без знаний вне них; проверено ли руководство переходом, а не написано по памяти."
    ),
    work: crate::work::w_pilot_upgrade_guide,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Руководство проверено двумя переходами пилота B на клоне: первый нашёл пять дефектов инструмента (срез s-pilot-transition), второй прошёл по выводу upgrade 0.5.2 0.7.0 с начальным утверждением прав и двумя приземлениями после него; калитка пилота зелёная, оригиналы пилотов не тронуты."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено отчётами переходов и состоянием оригиналов до и после."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Записи upgrade! и заголовок руководства называют выпуск 0.7.0, а следующий выпуск — 0.9.0 (решение сопровождающего)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Перемаркировка записей и руководства под номер выпуска — шаг подъёма версии, не этой работы."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Четыре известных пробела раздела 6 (ls/show/refs не знают новых записей; нет исхода «отвечено инвариантом»; срок у наблюдения; область и мера rule!) жили бы прозой."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Заведены записями intake! i-access-new-records, i-intake-answered, i-observation-due, i-rule-scope со сроком 2026-11-15."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
