use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-frozen-agent",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Агент"),
        model: NonEmptyStr::new("model-x"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    },
);
