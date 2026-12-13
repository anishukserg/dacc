use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-hash-pipe",
    title: NonEmptyStr::new("Калитка не виснет на хэшах файлов журнала, когда ответ git больше буфера pipe"),
    slice: crate::slice::s_agent_harness,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Калитка отвечает на коммит вердиктом: шаг journal хэширует файлы событий через git hash-object --stdin-paths, но proof::run_with_input пишет весь список путей в stdin раньше, чем читает stdout; когда ответ git больше буфера pipe (8 КБ у пользователя сверх pipe-user-pages-soft уже при 325 файлах журнала, 64 КБ — от нескольких тысяч путей), git и калитка ждут друг друга, и коммит висит без вердикта.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("proof::run_with_input пишет вход git из отдельного потока, пока читает вывод: шаг journal на 4000 файлах событий (около 164 КБ ответа git) отвечает при любом размере буфера pipe. Тест journal_gate::many_event_files_do_not_hang_the_journal_step с тайм-аутом 60 с падает на прежнем коде и проходит на новом; хэши и коды возврата прежние."),
);
