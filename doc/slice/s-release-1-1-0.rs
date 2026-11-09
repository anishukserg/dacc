use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-1-1-0",
    title: NonEmptyStr::new("Выпуск 1.1.0: проекты владельца идут на одной версии"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Версия рабочего пространства — 1.1.0, крейты DACC зависят друг от друга точной версией; правила, зависящие от закрепления, судят по версии своего ввода; пробный перевод пилота B на неопубликованном дереве прошёл, и его находки разобраны; CHANGELOG и руководство перехода называют 1.1.0; тег v1.1.0 стоит на коммите выпуска, публикацию и push делает сопровождающий."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
