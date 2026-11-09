use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-tool-tree-compat",
    title: NonEmptyStr::new("Инструмент новее дерева: сверка, порождённые файлы, сверка до записи"),
    angle: NonEmptyStr::new("Прочитал version.rs (relate, порог, источник версии), правки regen.rs, commit.rs и work_done.rs, вспомогательный код тестов, отчёт о проверке на настоящей v1.0.0 и порче формы; тесты читал по таблице порч, а не построчно. Настоящей совместимости 1.1 с 1.2 проверить нельзя, потому что 1.2 нет: она проверена подменой версии в отладочной сборке, а форма 1.0 — настоящей сборкой тега v1.0.0 у автора. Прогоны и порчи делал автор, логи я читал дайджестом."),
    work: crate::work::w_tool_tree_compat,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("f616498fa5e3b900fae285448dc624174f3c29a5")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("В первом снимке commit и emit писали порождённые файлы раньше сверки версии. Владелец поднимет глобальный cargo-dacc, пока пилот B на 0.6: обычный коммит там переписал бы его файлы формой инструмента, и только потом калитка отказала бы, оставив испорченное дерево. Нашёл автор."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Сверка идёт первой в commit, включая --no-regen, и во всех видах emit, включая --check; файлы не меняются ни на байт. Побочно 109 тестов с закреплением ниже порога теперь задают версию инструмента явно: смысл их проверки прежний.") },
        },
        Finding {
            text: NonEmptyStr::new("Строка о пропуске перепорождения печаталась через глобальный AtomicBool, хотя шапка regen.rs обещает, что глобального состояния нет."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Состояние убрано: строку печатает точка входа команды. Защиту от повтора при второй попытке work done ни один тест не держит (порча 36): дубль строки безвреден, принято.") },
        },
        Finding {
            text: NonEmptyStr::new("Решение 48 обещало отказ при расхождении в обе стороны, что после этой работы неверно."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Решение и его ограничение приведены к правде со ссылкой на решение 76.") },
        },
        Finding {
            text: NonEmptyStr::new("Подмена версии инструмента живёт в коде продукта под cfg(debug_assertions). Отладочная сборка cargo-dacc, поставленная случайно, подчинилась бы переменной."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято: иначе инструмента новее дерева не получить до следующего выпуска. Автор показал, что в релизной сборке строки нет; сам релизный бинарь с переменной не запускался.") },
        },
        Finding {
            text: NonEmptyStr::new("Сквозной тест идёт на образце без журнала и уровней и с gate_command вместо обычных шагов: журнал образца называет выдуманные коммиты, поэтому clippy, nextest и документация под инструментом новее дерева этим тестом не проверены."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято на 1.1: настоящая закреплённая сборка, work new, work done, хуки и commit проходят; обычные шаги калитки под инструментом новее дерева проверит только появление 1.2.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
