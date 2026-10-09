use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-coverage-badge",
    title: NonEmptyStr::new("Плашка покрытия без внешнего сервиса"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Покрытие считает cargo-llvm-cov, процент публикуется JSON-ом для shields.io на ветку coverage-badge работой с правом записи, отделённой от исполнения кода; архивного загрузчика codecov и секрета CODECOV_TOKEN в CI нет."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
