use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-anchor-rerun",
    title: NonEmptyStr::new("Удаление якоря ломает инкрементальную сборку"),
    slice: crate::slice::s_honest_proofs,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_anchor_rerun,
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "emit_anchors объявляет rerun-if-changed на каждый сканируемый каталог и на HEAD git для константы COMMIT; интеграционный тест собирает реестр-фикстуру, удаляет размеченную функцию и требует ошибку инкрементальной сборки; атака на дрейф ссылается на удалённый якорь."
    ),
);
