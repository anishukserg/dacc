use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-hook-verdict",
    title: NonEmptyStr::new("Выпуск 1.2: хук коммита печатает вердикт калитки полностью"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "В дереве с инструментом хук коммита называет attacks и tests (профиль, skipped tests, binaries), как прямой cargo dacc gate; тест, красный до правки, держит это."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
