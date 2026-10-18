use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-quality-of-done",
    title: NonEmptyStr::new(
        "Чтение сделанного: слой доступа, контрактная дисциплина, гейт и очередь модели агентов"
    ),
    angle: NonEmptyStr::new(
        "Качество и честность реализации: ответы инструмента против факта, дупликация форм и разборов, бюджет модулей, готовность дерева к задачной модели агентов — поверх уже починенных гейта и лока журнала."
    ),
    work: crate::work::w_access_answers,
    reviewer: Reviewer::Profile(crate::admission::a_maintainer),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Ответы слоя доступа утверждали больше, чем проверено: счётчики карты теряли стадию landed from history (20 работ из 142), ошибка map печатала литерал {flag} вместо имени аргумента, поле truncated у ls несло константу без усечения, а where извлёк якорь из комментария — объявлены ограничением l-access-answers и устранены работой w-access-answers с тестами-доказательствами."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Один реестр читался двумя разборами — значениями полей в калитке и подстроками в слое доступа, а строку JSON экранировали три реализации с разным поведением; форма ответа зависела от места чтения — объявлено l-two-parsers и сведено в одно место работой w-access-split; библиотечная форма dacc-access остаётся остаточной границей чтения."
            ),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new(
                "Контроля размера файлов не было: access.rs в 1502 строки, gate.rs в 1458 и work.rs в 1422 вышли за бюджет чтения — w-access-split разбирает access.rs на модули по командам, w-file-size-gate вводит тест калитки с именованным baseline."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Механизм declare_baseline! и ратчет объявлены решением 40, но не построены: новая строгая проверка вводилась либо со всем долгом, либо никак — объявлено ограничением l-baseline-not-built и работой w-declare-baseline; для бюджета модулей ратчет впервые введён именованным baseline в тесте калитки."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Модели задач агентов не было: работа не бралась с допуском, параллельные агенты делили бы задачу молча, и WIP ничем не держался — заведён срез s-agent-task-model и работа w-work-next: work next с допуском, started под локом журнала и WIP-лимитом из настройки."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "RedBefore доказывал существование функции именем, а не теста: git grep по fn <имя> принимает любую функцию и префикс имени — усиление (проверка атрибута #[test]) остаётся следующим шагом после s-proof-honesty, находка названа этим чтением."
            ),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new(
                "Метрика «коммиты с основанием» считала строки трейлеров, а не коммиты: коммит с двумя трейлерами удваивал счёт — устраняется работой w-access-answers вместе с прочей честностью счётчиков."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Установленный бинарник cargo-dacc отставал от дерева (0.3.0 против 0.4.0): команды AGENTS.md отвечали unknown command, состояние работ врало — причина вне дерева, хуки строят инструмент из рабочего дерева и не пострадали; переустановлен, а сверка версии бинарника с деревом остаётся открытой границей."
            ),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 10, 1),
);
