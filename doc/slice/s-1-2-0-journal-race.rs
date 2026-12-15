use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-journal-race",
    title: NonEmptyStr::new("Выпуск 1.2: журнал под одним замком — событие одной команды не уходит в коммит другой, откат не стирает закоммиченное"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "commit и work done берут журнальный замок; откат записи журнала не трогает событие, уже вошедшее в HEAD; гонка commit и work drop покрыта тестом."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
