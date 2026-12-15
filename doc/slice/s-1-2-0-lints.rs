use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-lints",
    title: NonEmptyStr::new("Выпуск 1.2: линты по стандарту портфеля с LINT-DEBT и храповиком, найденные места исправлены"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "clippy.toml и таблицы линтов рабочего пространства следуют стандарту портфеля (с clippy::cargo на уровне warn); пары крейт × линт больше 30 мест записаны как LINT-DEBT, храповик — git grep -c; пары до 30 мест исправлены; обёртка clippy-driver включена или нет по замеру после ускорения тестов (решение 82, бриф штаба 2026-12-15 о линтах)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
