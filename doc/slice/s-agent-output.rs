use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-output",
    title: NonEmptyStr::new("Ответ инструмента полон для агента"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Каждая команда кончается строкой вердикта с кодом, отказ называет причину до журнала и команду исправления, изменяющая команда называет следующий шаг; машинный формат у всех команд; status отвечает о положении одним вызовом; help объявляет все команды."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
