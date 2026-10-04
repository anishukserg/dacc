use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-access-owner-gates",
    title: NonEmptyStr::new("Владелец, гейты, уровень и граф в слое доступа"),
    thrust: crate::thrust::t_access_layer,
    outcome: NonEmptyStr::new(
        "where --file называет владельца (авторов решений) и обязательные гейты; conformance объявляет уровень L0–L4 записью; survey разворачивает граф зависимостей крейтов."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
