use crate::taxonomy::Subsystem;
use dacc::{taxon, BlastRadius, NonEmptyStr, WorkOrigin};

dacc::work!("w-facade-obligation",
    title: NonEmptyStr::new("Погашение обязательства образца фасада"),
    slice: crate::slice::s_facade_done,
    origin: WorkOrigin::Obligation(crate::obligation::o_facade),
    taxon: taxon!(Subsystem, Docs),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Обязательство погашено.");
);
