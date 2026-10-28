use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-diag",
    title: NonEmptyStr::new("Диагностика сборки: структурный digest"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "cargo dacc digest <файл|каталог> читает существующие журналы и собирает digest из --message-format=json (решение 71, ридер отдельно от раннера): различное сообщение — код, главный спан и rendered, повторы и производные — счётчиком, предупреждения — кодами, упавшие тесты — именами; digest называет число подавленных сообщений и путь к полному журналу; ридер ничего не запускает; отказ шага калитки показывает тот же digest вместо окна строк — интеграцией, после ридера."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
