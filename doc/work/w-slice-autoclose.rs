use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-slice-autoclose",
    title: NonEmptyStr::new("Закрытие среза в коммите последней работы"),
    slice: crate::slice::s_one_commit_work,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Если приземляемая работа последняя в срезе и контракт среза выполнен, коммит work done несёт событие closed; иначе срез остаётся открытым и next: называет slice close; тест на оба случая."
    ),
);
