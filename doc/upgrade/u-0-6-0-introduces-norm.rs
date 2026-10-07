use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-introduces-norm",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("decisions and specifications carry a norm marker"),
    how: NonEmptyStr::new(
        "add introduces_norm: false to every adr! and rfc! record; mark it true where a document declares a norm, and record an obligation or land a Decision/Specification work for it"
    ),
);