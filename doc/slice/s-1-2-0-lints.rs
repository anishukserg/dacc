use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-lints",
    title: NonEmptyStr::new("Выпуск 1.2: линты по стандарту портфеля с LINT-DEBT и храповиком, найденные места исправлены"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "clippy.toml и таблицы линтов рабочего пространства следуют стандарту портфеля (с clippy::cargo на уровне warn); линты, которые проект пока не исполняет, записаны как LINT-DEBT с храповиком; 1273 места, требующие исправления по замеру, исправлены (решение 82)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
