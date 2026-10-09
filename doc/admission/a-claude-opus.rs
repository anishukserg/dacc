use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-claude-opus",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Claude"),
        model: NonEmptyStr::new("claude-opus-5-5"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    },
);
