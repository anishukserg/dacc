use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-digest-torn-line",
    title: NonEmptyStr::new("Выпуск 1.2: digest не теряет сообщение cargo, когда stderr ложится в хвост строки JSON"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "строка журнала с текстом stderr после значения JSON cargo судится как сообщение cargo и строка stderr, ошибка и её причина названы; тест, красный до правки, держит это."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
