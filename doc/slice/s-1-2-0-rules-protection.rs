use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-rules-protection",
    title: NonEmptyStr::new("Выпуск 1.2: защита файлов правил качества — любая правка ослабление с Dacc-Loosen и правом loosen"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Любая правка защищённой части правил качества (clippy.toml, .clippy.toml, deny.toml, rustqual.toml в любом каталоге; секции линтов в каждом Cargo.toml) без трейлера Dacc-Loosen отклоняется хуком коммита, а приземление требует права loosen; TOML не разбирается; база, где одни удаления строк, проходит без владельца; сужение списков защиты — ослабление (решение 82)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
