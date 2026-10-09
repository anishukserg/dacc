use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-agent",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Зу"),
        model: NonEmptyStr::new("mimo-v2.6-pro"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    },
);
