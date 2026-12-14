use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-names-identifiers",
    title: NonEmptyStr::new("Выпуск 1.2: щель стража имён — исключение перечня границы идёт идентификаторами, а не файлами"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Исключение в перечне doc/names-boundary.txt освобождает идентификаторы границы, а не файлы целиком; перечень входит в защищённые файлы; карточка ревью называет правку перечня и его файлов как не сдвигающую границу вперёд (решения 81 и 82)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
