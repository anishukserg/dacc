use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-pilot-adoption",
    title: NonEmptyStr::new("Пилоты AngaraERP и nerpa переходят на текущий DACC"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Выпуск с полным набором публикации; руководство и шаги upgrade! от 0.5.2; у пилотов правила xtask заменены записями rule!, зеркала инструкций — emit all, таблицы заявок — intake!."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
