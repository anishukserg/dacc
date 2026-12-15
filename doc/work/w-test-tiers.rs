use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-tiers",
    title: NonEmptyStr::new("Ярусы тестов: профиль nextest для коммита по необязательному ключу dacc.toml, тяжёлые тесты первыми"),
    slice: crate::slice::s_1_2_0_test_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Необязательный ключ dacc.toml (имя предлагает исполнитель, например commit_test_profile) называет профиль nextest яруса коммита; без ключа гоняются все тесты, как в 1.1. Посадка и gate --full гоняют все тесты всегда. Вердикт коммита называет пропущенные тесты и число бинарей, исключённых профилем целиком (тесты внутри них nextest не считает). Ввод ключа и смена имени профиля — ручка ослабления, снятие ключа свободно. Для dacc — профиль fast в .config/nextest.toml без тяжёлых бинарей, тяжёлые стартуют первыми (priority). Ограничение l-commit-tier-subset (Accepted) записано. Ключ в dacc.toml самого dacc не задаётся: его вводит работа w-test-tiers-enable, её сажает владелец правом loosen. Тесты: без ключа — все тесты; с ключом — тесты профиля; посадка — все тесты; ручка ловит ввод ключа. В сдаче названы числа: тестов в профиле и вне него, время коммита до и после."),
);
