use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-sonnet-profile",
    title: NonEmptyStr::new("Профиль допуска для субагентов Sonnet"),
    slice: crate::slice::s_l4_independence,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Запись admission! a-claude-sonnet (агент Claude Sonnet, claude-sonnet-5-5) с правами авторства и приземления, без irreversible и loosen: субагент пишет и приземляет работу, проверяющий Claude Opus пишет review! до приземления — независимость по радиусу crate выполнима в работе самого DACC."),
);
