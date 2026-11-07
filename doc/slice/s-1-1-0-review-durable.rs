use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-review-durable",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — приземление проверяемо на чистом клоне"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Приземление работы радиуса crate и выше остаётся проверяемым третьей стороной на чистом клоне: ревью называет коммит истории, ритуал work done без путей работает без пустых коммитов, а подписанная владельцем граница закрывает приземления до правила."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
