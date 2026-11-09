use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-pilot-observations",
    title: NonEmptyStr::new("Наблюдения пилота закрыты: состав гейта и генератор происхождений"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Композиция gate_command пересмотрена по опыту пилота B, где команда проекта заново выражает состав шагов гейта, и решение записано; work new выражает --origin obligation сценарием и рендером."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
