use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-hash-pipe-hardening",
    title: NonEmptyStr::new("Калитка: тест хэшей журнала держит сопоставление ответа git, запись входа не паникует без потока"),
    slice: crate::slice::s_1_1_0_release,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("Решение штаба по находкам P3-1 и P3-3 ревью фикса гейта w-gate-hash-pipe, часть фикса гейта выпуска 1.1 (D-004.7).") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Тест journal_gate::many_event_files_do_not_hang_the_journal_step после коммита 4000 событий меняет один файл события и ждёт в выводе калитки ровно одну строку event file changed по этому файлу, так что он закрепляет и факт хэширования, и сопоставление ответа git путям на большом ответе. proof::run_with_input порождает поток записи через Builder::spawn_scoped: отказ ОС дать поток — None, без паники и зависания; stdin закрывается, ребёнок дожидается."),
);
