use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-contract-invariants",
    title: NonEmptyStr::new("Каждый контракт спецификации имеет запись инварианта"),
    thrust: crate::thrust::t_contract_discipline,
    outcome: NonEmptyStr::new(
        "Каждый контракт спецификаций RFC-0001, RFC-0002 и RFC-0003 имеет запись invariant! с живым якорем и статусом Enforced: обход назван, атакующий тест опробован."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
