use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-diag-command",
    title: NonEmptyStr::new("Команда diag: структурный digest диагностики сборки"),
    slice: crate::slice::s_agent_diag,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_071),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc diag [check|clippy|test] запускает cargo с --message-format=json и печатает digest: различное сообщение ошибки — код, главный спан и rendered, повторы и производные — счётчиком, предупреждения — кодами со счётчиками, упавшие тесты — именами с утверждениями; digest называет точное число подавленных сообщений и путь к полному журналу; команда работает в любом cargo-дереве, без реестра."),
);
