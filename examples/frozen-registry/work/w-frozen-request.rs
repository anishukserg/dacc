use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-frozen-request",
    title: NonEmptyStr::new("Работа из заявки"),
    slice: crate::slice::s_frozen_open,
    origin: WorkOrigin::Request(crate::intake::i_frozen_request),
    taxon: taxon!(Subsystem, Docs),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Заявка исполнена."),
);
