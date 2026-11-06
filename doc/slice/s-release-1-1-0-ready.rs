use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-1-1-0-ready",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — жизненный цикл ограничений и честность"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Ограничение имеет статус Live, Accepted или Resolved(работа), сверка сборки судит состояние по свёртке журнала и не даёт приземлённой работе оставаться объявлением живого ограничения, а снятому — ссылаться на неприземлённую работу; команды слоя доступа честны: ls slice называет состояние среза из журнала, усечение JSON называет shown и total; время цикла считается от захвата и называет покрытие; крейт экспорта носит имя экспорта; границы Resolved названы в честных границах GUARANTEES.md; выпуск подготовлен: CONTRIBUTING называет выпуск, CI сверяет версию с crates.io, тег v1.1.0 стоит на релизном коммите, публикацию и push делает сопровождающий."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
