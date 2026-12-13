use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-dupes-1-1-0",
    title: NonEmptyStr::new("Текстовые копии функций вне тестов: свести к одной, обёртки JSON к одной"),
    slice: crate::slice::s_1_1_0_dupes,
    origin: WorkOrigin::Request(crate::intake::i_dupes_1_1_0),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Копии status_name, state_name, is_full_object_id и is_full_id, find_map, with_index, map_err и вторая обёртка JSON убраны: DocStatus::name(), WorkState::name() и dacc_journal::format::is_hash — новые публичные API, названы в Upgrade notes; читатель digest — crate::json_read с пределом 1024; cargo dupes вне тестов находит только is_finished."),
);
