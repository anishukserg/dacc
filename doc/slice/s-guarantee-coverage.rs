use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-guarantee-coverage",
    title: NonEmptyStr::new("Обещания GUARANTEES.md покрыты атаками построчно"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "Каждое обещание GUARANTEES.md с силой «невозможно» или «компилятор» имеет запись guarantee! с атакующим compile_fail-тестом и позитивным контролем по решению 41; обещания без атаки названы пробелами покрытия явно."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
