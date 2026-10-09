use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-journal-concurrency",
    title: NonEmptyStr::new("Журнал многих исполнителей (решение 57)"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Две рабочие копии одного клона не берут одну работу; параллельные ветки сливают журнал без конфликта; порядок свёртки не зависит от часов; повтор после слияния отменяется дописанным void; запись журнала атомарна; захват протухшей блокировки не гонится."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
