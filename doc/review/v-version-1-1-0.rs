use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-version-1-1-0",
    title: NonEmptyStr::new("Версия 1.1.0 и правила по версии своего ввода"),
    angle: NonEmptyStr::new("Прочитал правки version.rs и корневого Cargo.toml, разницу снимков и красный прогон по отчёту автора; тесты правил читал по таблице порч, а не построчно. Прогоны и порчи делал автор, логи я читал дайджестом. Настоящий cargo publish недоступен: 1.1.0 не опубликован, автор упаковал крейты локально и видел =1.1.0 в манифесте."),
    work: crate::work::w_version_1_1_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("f89fe64c48615d2afa336a0b0bfc9d864036b2db")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Правило выпуска велело поднимать NEXT_RELEASE разом. При дереве старше инструмента это снимало бы с него правила, которые его уже судили; автор показал это: подъём до 1.1.0 краснит 74 теста ослабления, расследования и журнала, а тест приземлений из истории не краснел вовсе, потому что закреплял версию инструмента."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Константа заменена постоянной версией ввода у каждого правила, сканер исходников требует у каждого вызова своей константы, тест истории исправлен. Порча «константа и таблица вместе» ловится только литералами 1.0.0 в тестах ослабления: их нельзя обновлять заодно.") },
        },
        Finding {
            text: NonEmptyStr::new("Решение 76 ссылалось на убранную константу."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Фраза заменена на постоянную версию ввода. Исторические записи выпуска 1.0.0 и v-gate-landing-recheck остаются как были.") },
        },
        Finding {
            text: NonEmptyStr::new("Подъём версии покраснил init_command: команда зовёт cargo update, а =1.1.0 ещё не опубликован. Между коммитом версии и публикацией калитка иначе была бы красной."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Тест подменяет крейты путевой заменой, как сквозной. init на опубликованных 1.1.0 проверить можно только после публикации: это остаётся на выпуск.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
