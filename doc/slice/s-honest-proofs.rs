use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-honest-proofs",
    title: NonEmptyStr::new("Доказательства исполняются, а не заявляются"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "RedBefore исполняет тест до и после починки; исследование не приземляет код; удаление якоря ломает инкрементальную сборку и атака на дрейф это доказывает; каждая атака отказывает по названной причине, а пол атак равен их числу."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
