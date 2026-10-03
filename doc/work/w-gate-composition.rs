use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::{InquiryOutcome, WorkOrigin};
use std::num::NonZeroU16;

dacc_work::work!("w-gate-composition",
    title: NonEmptyStr::new("Состав шагов гейта при делегировании gate_command"),
    slice: crate::slice::s_pilot_observations,
    origin: WorkOrigin::Inquiry {
        question: NonEmptyStr::new(
            "Решение 28 заменило стандартные шаги калитки командой проекта, и пилот nerpa показал издержку: команда заново выражает состав fmt/clippy/test. Должна ли калитка предлагать дополнение к своим шагам вместо замены, или замена и есть верный компромисс?"
        ),
        produces: InquiryOutcome::Adr,
        timebox_days: NonZeroU16::new(2).unwrap(),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "ADR: замена против дополнения шагов при gate_command, с издержками обоих; если решение меняет форму настройки — сценарий калитки это показывает."
    ),
);
