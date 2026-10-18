use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-land-independence",
    title: NonEmptyStr::new("Ревью проверки независимости при приземлении"),
    angle: NonEmptyStr::new(
        "Обходится ли требование независимости: откуда берутся проверки и профили, кто автор, можно ли понизить радиус, засчитывается ли посторонний проверяющий, честно ли приближены виды независимости ADR-66."
    ),
    work: crate::work::w_land_independence,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Проверки и профили читаются из дерева родителя приземляемого коммита, радиус — строжайший из родителя и коммита, Reviewer::Outside не засчитывается, открытые находки ищутся во всех проверках работы, подсчёт состояний не видит слов внутри строк и комментариев. Обходов в пределах команд work land и work done не найдено."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением land_independence.rs и independence.rs и тестами land_independence_*."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Проверка не привязана к проверенному дереву: review!, написанный к раннему состоянию работы, засчитывается и после того, как код переписан."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Вынесено в работу w-review-binds-tree (срез s-l4-hardening)."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Калитка не перепроверяет права и независимость новых событий landed: их судят только work land и work done, и журнал, дописанный руками мимо команд, обходит обе проверки. Ограничение общее с правами приземления и существовало до этой работы."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Вынесено в работу w-gate-landing-recheck (срез s-l4-hardening)."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Виды ADR-66 «вне команды», «обе стороны контракта» и «вне таксона» приближены различием личности, модели и вендора: в профилях допуска нет команды, стороны и таксона. Приближение названо в модуле independence и в таблице RADIUS_KINDS рядом с именами из ADR."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как честное приближение: оно задокументировано и строже не-автора; уточнение потребует полей команды в admission!."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 18),
);
