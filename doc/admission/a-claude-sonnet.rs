use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-claude-sonnet",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Claude"),
        model: NonEmptyStr::new("claude-sonnet-5-5"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    },
);
