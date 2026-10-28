use dacc_core::NonEmptyStr;
use dacc_work::{Identity, Rights};

dacc_work::admission!("a-qwen",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Qwen"),
        model: NonEmptyStr::new("z-ai/glm-5.3"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    },
);
