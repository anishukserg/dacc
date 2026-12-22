use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-gate-steps",
    title: NonEmptyStr::new("Выпуск 1.2: добавочные шаги гейта, базовая линия, дубли и циклы модулей внешними инструментами"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Гейт запускает добавочные шаги по ярусам commit, land и nightly (nightly — отдельным флагом); шаг базы сверяет строки ключ<TAB>описание с закоммиченной базой; cargo-dupes 0.2.1 и rustqual 1.8.3 судят дубли и циклы модулей с проверкой версии; база циклов — 4 цикла, 47 строк: малые циклы dacc-journal, dacc-cli и dacc-work разорваны (решение 82); шаг видит связи use верхнего уровня файла (ограничение l-cycles-use-edges)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
