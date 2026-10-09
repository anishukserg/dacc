use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Ledger долга: baseline с пределом и обязательным условием погашения",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Scan), taxon!(Subsystem, Cli)],
    context: r"
        Baseline (решение 40) уже ведёт ledger известного долга: каждая
        запись — имя нарушения и замороженная мера, ратчет не позволяет
        ни росту, ни молчаливому уменьшению. Но у baseline нет двух
        механизмов, требуемых гипотезой H4 (ADR-52): предела на число
        записей и обязательного условия погашения. Без предела долг
        растёт неограниченно; без условия погашения запись может жить
        вечно с пометкой «когда-нибудь».
    ",
    decision: r"
        Ledger долга — baseline, а не отдельный механизм. Дополнения:

        1. debt_capacity в dacc.toml: целое ≥ 1, максимальное число
           записей baseline. Gate отказывает, когда baseline превышает
           предел. Значение по умолчанию — 0 (ограничение отключено,
           обратная совместимость).

        2. Поле discharge у записи baseline: строка, обязательная
           при ненулевом debt_capacity. Называет условие погашения:
           slug работы (w-xxx), slug решения (adr-xxx) или текстовое
           условие с проверяемым критерием. Пустое условие или
           «когда-нибудь» — отказ.

        3. Gate-проверка: (a) число записей ≤ debt_capacity,
           (b) каждая запись имеет непустое discharge, (c) если
           discharge — slug записи реестра, запись существует.
        Проверка (a) пропускается при debt_capacity = 0.
    ",
    trade_offs: &[
        "Плюс: ledger долга использует существующий baseline — новый механизм не нужен",
        "Плюс: предел и условие погашения проверяются gate'ом, а не памятью",
        "Плюс: discharge — строка, а не ссылка типа; допускает текстовые условия (например, «после миграции X») наряду с slug'ами",
        "Минус: discharge — строка, а не типизированная ссылка; опечатка в slug не компилируется, а проверяется gate'ом (c)",
        "Минус: gate-проверка (b) отключается вместе с gate, в отличие от compile-time инварианта",
    ],
    constraints: &[
        "debt_capacity = 0 отключает ограничение; иначе baseline не может превысить предел.",
        "Каждая запись baseline несёт discharge: непустую строку при debt_capacity > 0.",
        "discharge = \"когда-нибудь\" или иная пустая по смыслу фраза — отказ gate.",
    ],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 10, 9),
    breaking: Breaking::Yes {
        migration: nonempty_str![
            "Добавить debt_capacity = \"0\" в dacc.toml для обратной совместимости.",
            "При debt_capacity > 0: добавить discharge в каждую запись baseline.",
        ],
    },
    code_refs: &[],
    related_rfcs: &[crate::rfc::rfc_2026_001, crate::rfc::rfc_2026_002],
);