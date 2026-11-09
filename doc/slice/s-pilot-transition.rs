use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-pilot-transition",
    title: NonEmptyStr::new("Переход пилота проходит без обходов"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Дефекты, найденные переходом пилота B с 0.5.2 на клоне, устранены: пилот приземляет работы после перехода, upgrade печатает шаги диапазона, отказ настройки называет ключ, work new берёт таксоны проекта, порождённый код проходит строгие lint-ы."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
