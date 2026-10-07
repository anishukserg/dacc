use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-obligation-reconciliation",
    title: NonEmptyStr::new("Сверка обязательств — вычислением, а не документом"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "Условие погашения обязательства — типизированный предикат, а не свободный текст; калитка сверяет обязательства с исполнителями норм в обе стороны и отказывает при расхождении; приземление работы, погашающей обязательство, фиксирует погашение в том же коммите."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);