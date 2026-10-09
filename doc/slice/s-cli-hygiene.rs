use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-cli-hygiene",
    title: NonEmptyStr::new("Инструмент и его тесты без скрытых дефектов"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Тема коммита не обходится строкой-комментарием; коды выхода различают причины; аргументы не поглощаются в значениях; инструмент собирается вне Unix; JSON экранирован; путь реестра в dacc.toml не выходит из репозитория; тесты не делят окружение процесса."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
