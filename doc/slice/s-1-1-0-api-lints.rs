use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-api-lints",
    title: NonEmptyStr::new("Публикация 1.1.0: восемь мест, где линты стандарта требуют правки, исправлены до выпуска"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Восемь мест, где clippy стандарта (avoid-breaking-exported-api = false) требует правки, исправлены в 1.1 или помечены #[expect(clippy::<линт>, reason = \"…\")] у самого места, а не на крейт: непубличные места поправлены без следа в API, публичные названы в Upgrade notes с шагом перехода для чужого кода и реестра, перепроектирование держится меткой API-2.0 с причиной; clippy стандарта на этих местах не срабатывает, проверка выпуска tools/release/check зелёная."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
