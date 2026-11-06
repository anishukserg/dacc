use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-1-1-0-ready",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — статус ограничения и честные ответы"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Ограничение имеет статус Live, Accepted или Resolved(работа): «принято и починено одновременно» невыразимо типом, команды слоя доступа называют все три состояния без прочерка, запись перехода учит новой форме, а руководство перехода честно называет форму своей репетиции. Ответы инструмента говорят факт: drift-индекс знает все три формы тестового файла CONTRIBUTING, статус среза читается из свёртки журнала, как у map, выбор Defect назван в ответе work new с Divergence, усечение map в json называет показанное и полное число записей."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
