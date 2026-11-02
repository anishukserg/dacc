use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-frozen-done",
    title: NonEmptyStr::new("Закрытый срез образца"),
    thrust: crate::thrust::t_frozen,
    outcome: NonEmptyStr::new("Все работы среза завершены: приземлены, восстановлены из истории или сняты."),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
