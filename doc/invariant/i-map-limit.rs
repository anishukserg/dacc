use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-map-limit",
    specification: crate::rfc::rfc_2026_003,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "потолок мог применяться после сериализации — усечённый ответ уходил бы за 8 КБ"
        ),
        tests: nonempty![crate::anchor::map_cap_enforced],
    }),
    statement: NonEmptyStr::new(
        "Ответ map не превышает 8 КБ независимо от размера проекта."
    ),
    rationale: "MAP_LIMIT — константа потолка, и усечение идёт до сериализации (работа w-cap-before-render): записи ответа добавляются до потолка, поэтому размер проекта не раздувает ответ. Обход опробован тестом map-cap-enforced: реестр с избытком записей отвечает не длинее 8 КБ, а усечение названо явно.",
    enforced_by: &[crate::anchor::map_limit, crate::anchor::explicit_truncation],
    tests: &[crate::anchor::map_cap_enforced],
);
