use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-1-0-0",
    title: NonEmptyStr::new("Выпуск 1.0.0: полная лестница L1–L4 на самом DACC"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Версия рабочего пространства — 1.0.0 вместе с path-зависимостями и NEXT_RELEASE; записи upgrade! и руководство перехода называют 1.0.0; CHANGELOG перепорождён; DACC объявляет L4 своих подсистем, и калитка это сверяет; тег v1.0.0 стоит на коммите выпуска, публикацию и push делает сопровождающий."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
