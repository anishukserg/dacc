use dacc::{Identity, NonEmptyStr, Rights};

dacc::admission!("a-facade-agent",
    identity: Identity::Agent {
        name: NonEmptyStr::new("Агент"),
        model: NonEmptyStr::new("model-x"),
    },
    rights: Rights {
        authorship: true,
        landing: true,
        irreversible: false,
        loosen: false,
    };
);
