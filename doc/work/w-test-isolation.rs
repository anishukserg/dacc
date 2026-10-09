use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-isolation",
    title: NonEmptyStr::new("Тесты инструмента не делят окружение"),
    slice: crate::slice::s_cli_hygiene,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_shared_test_env,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Тесты передают DACC_EXECUTOR и другие переменные дочернему процессу, а не set_var; GIT_CONFIG_GLOBAL изолирован; проверка неизменности файла сравнивает содержимое, а не время."
    ),
);
