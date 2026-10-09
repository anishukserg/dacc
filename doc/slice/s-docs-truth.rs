use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-docs-truth",
    title: NonEmptyStr::new("Документы говорят то, что есть"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "DACC.md, CONTRIBUTING.md и GUARANTEES.md не расходятся с инструментом; реестровый крейт наследует линты рабочего пространства; публичная поверхность крейтов полна и без мёртвых ссылок."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
