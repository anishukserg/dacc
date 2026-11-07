use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-review-history",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — история приземлений до правила 79 закрыта границей, приземлённой владельцем"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Пересмотр приземлений на чистом клоне (pre-push, CI) принимает историю до правила 79: граница review_binding_through, которую приземлил профиль владельца с правом loosen, прощает приземлениям до неё привязку ревью к дереву, а все остальные проверки и все новые приземления остаются как есть. Граница названа честной записью ограничения l-review-binding-history."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
