use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-test-speed",
    title: NonEmptyStr::new("Выпуск 1.2: ярусы тестов и скорость проверки — быстрый коммит, тяжёлое на посадке, мутации по дифу, прогретая сборка e2e, очередь машины"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Коммит гоняет тесты профиля nextest по необязательному ключу dacc.toml, посадка и gate --full — все тесты; тяжёлые тесты стартуют первыми; e2e делят прогретый каталог сборки; мутации идут без e2e, по строкам работы на посадке или ночью по дифу дня; тяжёлые шаги калитки встают в очередь машины по flock (решение 84)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
