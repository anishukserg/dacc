use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-frozen-human",
    identity: Identity::Human {
        name: NonEmptyStr::new("Человек"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: true,
        loosen: true,
    },
);
