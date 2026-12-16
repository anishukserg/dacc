use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-day-fixes",
    title: NonEmptyStr::new("Выпуск 1.2: правки по итогам посадок — текст перехода о ранних коммитах работы и причина отказа git add"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Обе работы среза посажены: w-upgrade-earlier-commits и w-git-add-cause."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
