use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-test-speed",
    title: NonEmptyStr::new("Выпуск 1.2: ярусы тестов и скорость проверки — быстрый коммит, тяжёлое на посадке, мутации по дифу"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Коммит гоняет тесты профиля nextest по необязательному ключу dacc.toml, посадка и gate --full — все тесты; тяжёлые тесты стартуют первыми; мутации идут без e2e, по строкам работы на посадке или ночью по дифу дня (решение 84; решение 85: e2e-прогрев снят, очередь — 1.3)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
