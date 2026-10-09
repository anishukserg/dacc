use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-maintainer",
    identity: Identity::Human {
        name: NonEmptyStr::new("Анищук Сергей"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: true,
        loosen: true,
    },
);
