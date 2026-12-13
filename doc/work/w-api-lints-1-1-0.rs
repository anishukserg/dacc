use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-api-lints-1-1-0",
    title: NonEmptyStr::new("Восемь мест, где линты стандарта требуют правки: исправить в 1.1 или пометить API-2.0 у места"),
    slice: crate::slice::s_1_1_0_api_lints,
    origin: WorkOrigin::Request(crate::intake::i_api_lints_1_1_0),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Восемь мест исправлены или помечены #[expect] с причиной у самого места: Parsed, Marker, assemble — без следа в API; nonempty is_empty — `self.len() == 0`, без allow и expect; Proof::MutationProof переименован, Discharge потерял префикс By, check_inline_links обобщён по BuildHasher — все три названы в Upgrade notes; Rights — expect с меткой API-2.0; clippy стандарта на восьми местах чист, tools/release/check зелёный."),
);
