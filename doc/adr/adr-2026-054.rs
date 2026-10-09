use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Проверочная ёмкость — единственная ручка WIP-лимита",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Cli), taxon!(Subsystem, Methodology)],
    context: r"
        Текущий WIP-лимит — ручное число wip_limit в dacc.toml, никак не
        связанное с объявленной способностью команды проверять изменения.
        DACC.md L4 требует «verification capacity as a WIP limit»:
        лимит незавершённой работы — функция ёмкости проверки, а не
        произвольная настройка. ADR-52 (гипотеза H2) задаёт критерий
        провала: ёмкость объявлена, а лимит не изменился, или лимит
        меняется одной настройкой без изменения ёмкости.
    ",
    decision: r"
        Поле wip_limit в dacc.toml заменяется на verification_capacity:
        положительное целое. Команда объявляет, сколько параллельных
        работ может проверить её инфраструктура (гейты, ревью, контекст
        агентов). Лимит незавершённой работы равен verification_capacity
        напрямую: cargo dacc work next отказывает, когда работ в стадии
        started ≥ verification_capacity.

        Единственная ручка — одна настройка verification_capacity,
        поэтому лимит не может измениться без изменения ёмкости:
        критерий провала H2 из ADR-52 удовлетворён структурно.
        Проверяющее действие: gate в CI и pre-commit проверяют
        дерево, а не число работ; ограничение действует на границе
        выдачи (work next), а не на границе записи, — как и admission.
    ",
    trade_offs: &[
        "Плюс: команда вынуждена назвать реальную ёмкость, а не поставить произвольное число",
        "Плюс: лимит не может измениться без изменения ёмкости — критерий H2 выполнен структурно",
        "Плюс: одна ручка вместо двух (verification_capacity вместо verification_capacity + wip_limit)",
        "Минус: формула WIP = verification_capacity тривиальна; более сложная формула (деление на gates_per_work) добавит ценность позже, когда накопятся данные",
        "Минус: verification_capacity — поле конфигурации, а не физическое ограничение; завышенное число не остановит инфраструктуру, только DACC",
    ],
    constraints: &[
        "dacc.toml объявляет verification_capacity: положительное целое; отсутствие поля — ошибка конфигурации.",
        "Лимит незавершённой работы равен verification_capacity; поле wip_limit удалено.",
        "cargo dacc work next отказывает, когда число работ в стадии started ≥ verification_capacity.",
    ],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 10, 9),
    breaking: Breaking::Yes {
        migration: nonempty_str![
            "В dacc.toml: переименовать wip_limit в verification_capacity; значение сохранить.",
        ],
    },
    code_refs: &[],
    related_rfcs: &[crate::rfc::rfc_2026_002],
);