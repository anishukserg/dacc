use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-l4-independence",
    title: NonEmptyStr::new("L4: независимость проверки по радиусу"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "review! ссылается на работу, проверяющего и состояние находок; приземление работы большого радиуса требует проверки с подходящей независимостью; профиль не расширяет себе права без права loosen."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
