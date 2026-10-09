use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-rules-entry",
    title: NonEmptyStr::new("Правила: один код вердикта, макрос и безусловная калитка"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Крейт dacc-rules судит форму дерева; check_crate!() даёт ошибку компиляции в продуктовом крейте; шаг калитки rules сканирует все члены безусловно и проверяет присутствие макроса; проекции правил и исключений порождаются из реестра и проверяются на свежесть; текст вердикта у входов совпадает."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
