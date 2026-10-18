use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-tax-inventory",
    title: NonEmptyStr::new("Восемь налогов пилота nerpa против механизмов DACC"),
    angle: NonEmptyStr::new(
        "Снижение налога механизмом, а не советом: по каждому налогу пилота назван механизм и статус — снижен, частично снижен или не снижен."
    ),
    work: crate::work::w_tax_inventory,
    reviewer: Reviewer::Profile(crate::admission::a_maintainer),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Налог коммитов: около сорока коммитов на двенадцать логических изменений, половина — церемония. Механизм: события started, gate и landed в одном коммите приземления (решение 42), лейн коммита (решение 37). Статус: снижен — контент идёт отдельным коммитом, события журнала приземлением."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог журнала: восемьдесят четыре файла событий, по два на приземление. Механизм: журнал — одна append-only запись (решение 43). Статус: снижен — новое событие дописывает запись, а не плодит файл и коммит."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог выводимой прозы: номера, статусы и счётчики писались руками и устаревали. Механизм: выводимое выводится сканом (работа w-derived-prose), граница ревью зафиксирована. Статус: снижен."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог ручного замера: метрики собирались руками и не воспроизводились. Механизм: замер командой инструмента с названной командой и покрытием. Статус: снижен."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог шага внешних имён: шаг калитки external names ни разу не исполнился — список внешних имён пуст, и калитка честно отвечает «not run». Механизм: шаг существует и отказывается от ложного «прошло». Статус: частично снижен — на непустом списке шаг не проверен."
            ),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог локальных типов: проект держал копии типов dacc вместо зависимостей. Механизм: dacc поставляет эквиваленты локальных типов. Статус: снижен."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог handoff: передача независимого чтения была пересказом, а не протоколом. Механизм: handoff-протокол вердикта (решение 47). Статус: снижен."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Налог upgrade notes: инструкции повышения версии писались руками. Механизм: тип upgrade!, команда upgrade и порождение секции CHANGELOG — срезы s-upgrade-guide и s-changelog-generated направления t-reduce-tax. Статус: снижен."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Итог инвентаризации: семь из восьми налогов снижены механизмами, один — шаг внешних имён — снижен наполовину: механизм есть, доказательства на непустом списке нет. Это граница замера, а не закрытый вопрос: непустой список внешних имён проверяет шаг впервые."
            ),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 10, 4),
);
