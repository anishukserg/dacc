use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-work-done",
    title: NonEmptyStr::new("Команда work done: содержание и события в одном коммите"),
    slice: crate::slice::s_one_commit_work,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc work done <w> -m|-F … [-- paths] пишет содержание, запись работы и события started, gate, landed одним коммитом с полным ярусом калитки; landed ссылается на дерево без журнала и на вносящий коммит; свёртка и калитка принимают такую ссылку; тест на приземление одним коммитом."
    ),
);
