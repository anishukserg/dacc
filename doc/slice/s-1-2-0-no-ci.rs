use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-no-ci",
    title: NonEmptyStr::new("Выпуск 1.2: без CI на GitHub — проверка до push, лёгкий хук, снятие workflow, ночной ярус качества"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Проверка до push пишет вердикты по sha, хук pre-push идёт на sh и git без сборки и сети; workflow gate, coverage и mutation и плашки сняты, pages.yml остался; документы описывают модель без CI, локальный обход записан ограничением; покрытие и мутации — ночной ярус; тесты не зависят молча от установленных инструментов (решение 83)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
