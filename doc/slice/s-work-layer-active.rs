use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-work-layer-active",
    title: NonEmptyStr::new("Слой работы подтверждён: RFC-0002 из Draft в Active"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Цель RFC-0002 закрыта и подтверждена: обе проверяемые формулировки держатся, все пять инвариантов Enforced, схемы выхода Thrust, Slice, WorkItem, LedgerEntry и Gate на месте; после этого RFC-0002 поднимается из Draft в Active."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
