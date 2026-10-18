use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-landing-recheck",
    title: NonEmptyStr::new("Ревью перепроверки приземлений калиткой"),
    angle: NonEmptyStr::new(
        "Закрыт ли путь мимо work land через журнал, дописанный руками: на каких путях стоит перепроверка, судит ли она теми же функциями на тех же деревьях и не карает ли честную историю задним числом."
    ),
    work: crate::work::w_gate_landing_recheck,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Каждое новое событие landed судится теми же функциями, что work land: права в силе от родителя приземлённого коммита с исключением начальной загрузки, ослабление, независимость по радиусу с автором из события started, принадлежность коммита истории и работе; исполнитель берётся из события, а не из процесса. Перепроверка стоит в pre-commit, в pre-push и в шаге CI по диапазону push или PR, диапазон судится по коммиту; на истории DACC от github/master проходит."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено тестами gate_landing_recheck, gate_landing_range, pre_push и пробой на истории DACC."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Диапазон судился задним числом: первый push после работы отверг бы приземления, сделанные до правила независимости."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Исправлено в работе: коммит диапазона, закрепивший dacc-work ниже version::NEXT_RELEASE, не судится — тот же прецедент, что у msg-check --range; pre-commit судит всегда."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Граница: --no-verify локально обходит pre-commit до push, git push --no-verify обходит pre-push и ловится только CI после обновления ссылки; не дать ссылке обновиться может лишь защищённая ветка с обязательной проверкой."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Названо в GUARANTEES.md и в модуле journal_landing; защита ветки — настройка репозитория у сопровождающего."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Приземление с evidence = history, записанное руками для работы без событий, перепроверкой не судится."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Заведено заявкой i-history-evidence."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В DACC шаг CI ничего не судит до подъёма версии: рабочее пространство закрепляет 0.6.0; тесты диапазона жёстко называют 0.7.0."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Шаг выпуска 1.0: поднять version::NEXT_RELEASE и закрепления в тестах вместе с версией."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
