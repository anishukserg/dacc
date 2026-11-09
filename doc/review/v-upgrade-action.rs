use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-upgrade-action",
    title: NonEmptyStr::new("Запись upgrade называет действие, ответ называет обязательное"),
    angle: NonEmptyStr::new("Прочитал access/upgrade.rs целиком, поле и атаки в optional.rs, настоящий ответ upgrade 0.6.0 1.1.0, причины всех записей None в таблице автора. Тексты how сверил со старыми только на четырёх записях (gate-nextest, rule-scope, walk-all-targets, intake-outcomes): на них шаги и имена целы; остальные проверены по таблице, не по тексту. Проверил, что скрипты пилота B зовут только msg-check. Разметка на настоящем проекте не сверена: это делает пробный перевод пилота B. Прогоны и порчи делал автор, логи я читал дайджестом."),
    work: crate::work::w_upgrade_action,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("1d07b3ca5aed4eeb954b27043d07a701ebeaa151")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Первый снимок на главном случае 0.6.0 -> 1.1.0 называл 7 из 33 обязательных записей: потолок резал текст how раньше, чем список дошёл до записей 1.1, вопреки исходу работы."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Если how всех обязательных не умещается, все они идут по строке и названо, как прочесть текст; how показан у всех или ни у одной. Теперь названы все 27, ответ 8165 байт.") },
        },
        Finding {
            text: NonEmptyStr::new("Шесть записей (json-outcome, nothing-to-commit-exit, access-budgets, gate-diag, gate-tree-isolation, metrics-window) были размечены Required, хотя ломают только сторонний скрипт, разбирающий вывод, а не сборку, калитку или ритуал."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Переведены в None, текст how сохранён и говорит, что изменилось для такого скрипта.") },
        },
        Finding {
            text: NonEmptyStr::new("Сокращая тексты, автор нашёл два неверных утверждения в прежних записях: snapshot-dep-kinds обещал сборку на старом снимке, которую скан отказывает, intake-outcomes называл перечисление исчерпывающим."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Оба исправлены; snapshot-dep-kinds стала Required именно поэтому.") },
        },
        Finding {
            text: NonEmptyStr::new("Список Required не сверен с настоящим проектом: ошибка в разметке означает шаг, которого проект не сделает, и ни один тест этого не видит."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Проверяет пробный перевод пилота B: всё, что там сломается и не названо, возвращается правкой записей до выпуска.") },
        },
        Finding {
            text: NonEmptyStr::new("Записи 1.0 остались длинными, у пяти условных условие стоит внутри фразы, а не в начале: правка пересоздала бы блок 1.0.0 уже выпущенного CHANGELOG."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято: предел решения 76 относится к 1.1 и новее, а ответ называет эти записи строкой и без их текста.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
