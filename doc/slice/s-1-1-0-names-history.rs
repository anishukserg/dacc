use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-names-history",
    title: NonEmptyStr::new("Публикация 1.1.0: pre-push судит внешние имена только после границы истории"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "pre-push судит внешние имена только в коммитах после границы истории; граница — приземление w-names-guard (9cdd8fb), её хеш записан в перечне doc/names-boundary.txt; старые коммиты сохраняют имена (решение 81, ответ штаба 2026-12-13); push новой ветки судит только коммиты после границы, подложенное имя в новом коммите — отказ."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
