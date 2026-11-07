use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-limitation-lifecycle",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — жизненный цикл ограничения исполнен"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Храповик свёртки журнала не даёт приземлённой работе оставаться объявлением живого ограничения: 70 устаревших записей собственного реестра отмечены Resolved(работой) групповым переносом, ограничение Live, все объявляющие работы которого приземлены, и ссылка Resolved на неприземлённую работу или работу иного происхождения — ошибки компиляции с именем записи и следующим шагом, а граница Resolved — наследование RedBefore без подтверждения его достаточности — названа в честных границах GUARANTEES.md."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
